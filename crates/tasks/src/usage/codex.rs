//! Read the owning Codex session's append-only rollout, supplied explicitly by that session.
//! Only a growing counter whose increment is exactly the last reported call is evidence of a
//! call. A duplicate notification, gap, or reset cannot stand for a call we did not see.
use super::{Spent, Tokens};
use serde::Serialize;
use serde_json::Value;
use std::io::BufRead;

#[derive(Serialize)]
pub(crate) struct Call {
    end: u64,
    #[serde(flatten)]
    spent: Spent,
}

/// Do not infer a cache write lifetime or a service tier the rollout does not report.
fn tokens(last: &Value) -> Option<Tokens> {
    let input = last["input_tokens"].as_u64()?;
    let cache_read = last["cached_input_tokens"].as_u64()?;
    let output = last["output_tokens"].as_u64()?;
    if last
        .get("cache_write_input_tokens")
        .is_some_and(|n| n.as_u64() != Some(0))
        || input.checked_add(output)? != last["total_tokens"].as_u64()?
    {
        return None;
    }
    Some(Tokens {
        input: input.checked_sub(cache_read)?,
        cache_read,
        output,
        calls: 1,
        ..Tokens::default()
    })
}

pub(crate) fn read(mut file: impl BufRead, thread: &str, checkout: &str) -> Option<Vec<Call>> {
    let mut line = Vec::new();
    file.read_until(b'\n', &mut line).ok()?;
    if !line.ends_with(b"\n") {
        return None;
    }
    let header: Value = serde_json::from_slice(&line).ok()?;
    let meta = &header["payload"];
    if header["type"] != "session_meta"
        || meta["id"] != thread
        || meta["cwd"] != checkout
        || meta["model_provider"] != "openai"
        || !meta["forked_from_id"].is_null()
    {
        return None;
    }
    let mut end = u64::try_from(line.len()).ok()?;
    let mut total = 0;
    let mut model = String::from("codex/unknown");
    let mut speed = "unknown";
    let mut calls = Vec::new();
    loop {
        line.clear();
        file.read_until(b'\n', &mut line).ok()?;
        if !line.ends_with(b"\n") {
            return Some(calls);
        }
        end = end.checked_add(u64::try_from(line.len()).ok()?)?;
        let Ok(event) = serde_json::from_slice::<Value>(&line) else {
            // A corrupt whole line could be a call. The next cumulative reading must still
            // account for exactly its last call before we count it.
            continue;
        };
        let payload = &event["payload"];
        match event["type"].as_str() {
            Some("turn_context") => {
                model = payload["model"]
                    .as_str()
                    .filter(|name| !name.is_empty())
                    .unwrap_or("codex/unknown")
                    .into();
                speed = match payload["service_tier"].as_str() {
                    Some("default") => "standard",
                    Some("priority") => "fast",
                    _ => "unknown",
                };
            }
            Some("event_msg") if payload["type"] == "token_count" => {
                let info = &payload["info"];
                let Some(next) = info["total_token_usage"]["total_tokens"].as_u64() else {
                    continue;
                };
                let gain = next.checked_sub(total);
                if next < total {
                    // A lower total may be a stale notification. Keep the high-water mark.
                    continue;
                }
                total = next;
                if let Some(tokens) = tokens(&info["last_token_usage"])
                    && gain.is_some_and(|n| n > 0 && n == tokens.total())
                {
                    calls.push(Call {
                        end,
                        spent: Spent {
                            model: model.clone(),
                            speed: speed.into(),
                            tokens,
                        },
                    });
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn refuses_another_provider_thread_checkout_or_fork() {
        let read_header = |id: &str, cwd: &str, provider: &str, fork| {
            let header = json!({"type":"session_meta","payload":{
                "id":id,"cwd":cwd,"model_provider":provider,"forked_from_id":fork
            }});
            read(format!("{header}\n").as_bytes(), "ours", "/checkout")
        };
        assert!(read_header("ours", "/checkout", "openai", None).is_some());
        assert!(read_header("other", "/checkout", "openai", None).is_none());
        assert!(read_header("ours", "/other", "openai", None).is_none());
        assert!(read_header("ours", "/checkout", "other", None).is_none());
        assert!(read_header("ours", "/checkout", "openai", Some("parent")).is_none());
        assert!(read(b"" as &[u8], "ours", "/checkout").is_none());
    }

    #[test]
    fn retained_calls_keep_their_turn_model_and_reported_tier_after_partial_usage() {
        let header = json!({"type":"session_meta","payload":{
            "id":"ours","cwd":"/checkout","model_provider":"openai"
        }});
        let turn = |model, service_tier| json!({"type":"turn_context","payload":{"model":model,"service_tier":service_tier}});
        let count = |total| {
            json!({"type":"event_msg","payload":{"type":"token_count","info":{
                "total_token_usage":{"total_tokens":total},
                "last_token_usage":{"input_tokens":3,"cached_input_tokens":1,
                                    "output_tokens":2,"total_tokens":5}
            }}})
        };
        let file = [
            header,
            turn("model-a", "default"),
            count(5),
            count(5),
            count(1),
            count(10),
            turn("model-b", "priority"),
            count(20),
            count(25),
        ]
        .map(|event| event.to_string() + "\n")
        .concat();
        let calls = read(file.as_bytes(), "ours", "/checkout").unwrap();
        let models: Vec<_> = calls
            .iter()
            .map(|call| (call.spent.model.as_str(), call.spent.speed.as_str()))
            .collect();
        assert_eq!(
            models,
            [
                ("model-a", "standard"),
                ("model-a", "standard"),
                ("model-b", "fast")
            ]
        );
    }

    #[test]
    fn refuses_inconsistent_or_unsplittable_counts_and_does_not_add_reasoning_twice() {
        let last = json!({"input_tokens":10,"cached_input_tokens":3,"output_tokens":5,
                          "reasoning_output_tokens":2,"total_tokens":15});
        let one = tokens(&last).unwrap();
        assert_eq!(
            (one.input, one.cache_read, one.output, one.total()),
            (7, 3, 5, 15)
        );
        for (key, invalid) in [
            ("cached_input_tokens", json!(11)),
            ("output_tokens", Value::Null),
            ("total_tokens", json!(16)),
            ("cache_write_input_tokens", json!(1)),
            ("input_tokens", json!(u64::MAX)),
        ] {
            let mut wrong = last.clone();
            wrong[key] = invalid;
            assert!(tokens(&wrong).is_none(), "{key}");
        }
    }
}
