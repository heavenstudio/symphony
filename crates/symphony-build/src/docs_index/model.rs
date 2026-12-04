//! Encode document passages with the pinned, local Ollama model. Every request uses the numeric
//! loopback address, with curl configuration, proxies and redirects disabled.

use comrak::arena_tree::NodeEdge;
use comrak::nodes::NodeValue;
use comrak::{Arena, Options, parse_document};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::LazyLock;

const MODEL: &str = "snowflake-arctic-embed:33m";
const DIGEST: &str = "e8db018629b498a0a1a2eadbe8ab29477c1d7c4b6ba8ff2a69b0a6ed193713be";
pub(super) static VERSION: LazyLock<String> =
    LazyLock::new(|| format!("{MODEL}@{DIGEST}/markdown-passages-v1"));
pub(super) const DIMENSIONS: usize = 384;

const BATCH_SIZE: usize = 12;
const WORDS_PER_PASSAGE: usize = 96;
const BODY_PASSAGES: usize = 5;

/// The start, end and evenly spaced points between them. Short lists keep every point.
fn sample(length: usize, limit: usize) -> impl Iterator<Item = usize> {
    let count = length.min(limit);
    (0..count).map(move |i| i * (length - 1) / (count - 1).max(1))
}

/// Read link labels, inline code, prose and headings. Front matter, code listings, HTML and link
/// destinations do not describe the page to a reader. An outline and bounded, evenly spaced
/// passages give long studies representation through their final section.
fn passages(title: &str, markdown: &str) -> Vec<String> {
    let mut options = Options::default();
    options.extension.table = true;
    options.extension.front_matter_delimiter = Some("---".into());
    let arena = Arena::new();
    let root = parse_document(&arena, markdown, &options);
    let mut outline = Vec::new();
    let mut heading = None;
    let mut prose = String::new();
    for edge in root.traverse() {
        match edge {
            NodeEdge::Start(node) => {
                let data = node.data();
                let text = match &data.value {
                    NodeValue::Heading(_) => {
                        heading = Some(String::new());
                        continue;
                    }
                    NodeValue::Text(text) => text.as_ref(),
                    NodeValue::Code(code) => &code.literal,
                    _ => continue,
                };
                let target = heading.as_mut().unwrap_or(&mut prose);
                target.push_str(text);
                target.push(' ');
            }
            NodeEdge::End(node) if matches!(node.data().value, NodeValue::Heading(_)) => {
                if let Some(text) = heading.take()
                    && !text.trim().is_empty()
                    && text.trim() != title.trim()
                {
                    outline.push(text);
                }
            }
            NodeEdge::End(_) => {}
        }
    }

    let title: String = title.trim().chars().take(150).collect();
    let words: Vec<_> = prose.split_whitespace().collect();
    let count = words.len().div_ceil(WORDS_PER_PASSAGE);
    let mut texts = Vec::new();
    if !outline.is_empty() {
        let headings: Vec<String> = sample(outline.len(), 9)
            .map(|i| outline[i].trim().chars().take(80).collect())
            .collect();
        texts.push(format!("{title}. {}", headings.join(". ")));
    }
    for i in sample(count, BODY_PASSAGES) {
        // Even a short tail gets a full text window. Word and title clipping also bound JSON
        // size when a generated document contains an unbroken token hundreds of KiB long.
        let start = (i * WORDS_PER_PASSAGE).min(words.len().saturating_sub(WORDS_PER_PASSAGE));
        let window: Vec<String> = words[start..]
            .iter()
            .take(WORDS_PER_PASSAGE)
            .map(|word| word.chars().take(64).collect())
            .collect();
        texts.push(format!("{title}. {}", window.join(" ")));
    }
    if texts.is_empty() {
        texts.push(if title.is_empty() {
            "Untitled document".into()
        } else {
            title
        });
    }
    texts
}

fn request<T: DeserializeOwned>(port: u16, path: &str, body: Option<&Value>) -> Result<T, String> {
    let mut command = Command::new("curl");
    command
        .args([
            "-q",
            "--silent",
            "--show-error",
            "--fail-with-body",
            "--noproxy",
            "*",
            "--proto",
            "=http",
            "--connect-timeout",
            "3",
            "--max-time",
            "120",
        ])
        .arg(format!("http://127.0.0.1:{port}/api/{path}"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if body.is_some() {
        command
            .args([
                "--header",
                "Content-Type: application/json",
                "--data-binary",
                "@-",
            ])
            .stdin(Stdio::piped());
    }
    let mut child = command
        .spawn()
        .map_err(|e| format!("start curl for local Ollama: {e}"))?;
    let sent = if let (Some(value), Some(mut stdin)) = (body, child.stdin.take()) {
        stdin.write_all(value.to_string().as_bytes())
    } else {
        Ok(())
    };
    let result = child
        .wait_with_output()
        .map_err(|e| format!("read local Ollama: {e}"))?;
    if !result.status.success() {
        if let Ok(reply) = serde_json::from_slice::<Value>(&result.stdout)
            && let Some(message) = reply.get("error").and_then(Value::as_str)
        {
            return Err(format!("local Ollama /api/{path}: {message}"));
        }
        return Err(format!(
            "local Ollama /api/{path}: {}; start Ollama on 127.0.0.1:{port} and run `ollama pull {MODEL}`",
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    sent.map_err(|e| format!("write to local Ollama: {e}"))?;
    serde_json::from_slice(&result.stdout).map_err(|e| format!("local Ollama /api/{path}: {e}"))
}

#[derive(Deserialize)]
struct ModelTag {
    name: String,
    digest: String,
}

#[derive(Deserialize)]
struct Tags {
    models: Vec<ModelTag>,
}

#[derive(Deserialize)]
struct Embeddings {
    model: String,
    embeddings: Vec<Vec<f32>>,
}

pub(super) struct Encoder {
    port: u16,
}

impl Encoder {
    pub(super) fn new() -> Result<Self, String> {
        let encoder = Self { port: 11434 };
        encoder.verify()?;
        Ok(encoder)
    }

    fn verify(&self) -> Result<(), String> {
        let tags: Tags = request(self.port, "tags", None)?;
        match tags.models.iter().find(|entry| entry.name == MODEL) {
            Some(entry) if entry.digest == DIGEST => Ok(()),
            Some(entry) => Err(format!(
                "{MODEL} has manifest {}, expected {DIGEST}",
                entry.digest
            )),
            None => Err(format!(
                "install the local document embedding model with `ollama pull {MODEL}`"
            )),
        }
    }

    pub(super) fn encode(&self, docs: &[(String, String)]) -> Result<Vec<Vec<f32>>, String> {
        let mut sums = vec![vec![0.; DIMENSIONS]; docs.len()];
        let mut batch = Vec::with_capacity(BATCH_SIZE);
        for (i, (title, markdown)) in docs.iter().enumerate() {
            for text in passages(title, markdown) {
                batch.push((i, text));
                if batch.len() == BATCH_SIZE {
                    self.accumulate(&batch, &mut sums)?;
                    batch.clear();
                }
            }
        }
        if !batch.is_empty() {
            self.accumulate(&batch, &mut sums)?;
        }
        // A local pull may have replaced the tag during a long run.
        self.verify()?;
        for sum in &mut sums {
            normalize(sum)?;
        }
        Ok(sums)
    }

    fn accumulate(&self, batch: &[(usize, String)], sums: &mut [Vec<f32>]) -> Result<(), String> {
        let inputs: Vec<_> = batch.iter().map(|(_, text)| text).collect();
        let payload = json!({"model": MODEL, "input": inputs, "truncate": true,
            "options": {"num_gpu": 0, "num_ctx": 512}});
        let response: Embeddings = request(self.port, "embed", Some(&payload))?;
        if response.model != MODEL || response.embeddings.len() != inputs.len() {
            return Err(format!(
                "local Ollama returned unexpected model or passage count for {MODEL}"
            ));
        }
        for ((i, _), mut vector) in batch.iter().zip(response.embeddings) {
            if vector.len() != DIMENSIONS {
                return Err(format!(
                    "{MODEL} returned {} dimensions, expected {DIMENSIONS}",
                    vector.len()
                ));
            }
            normalize(&mut vector)?;
            for (sum, value) in sums[*i].iter_mut().zip(vector) {
                *sum += value;
            }
        }
        Ok(())
    }
}

fn normalize(values: &mut [f32]) -> Result<(), String> {
    let norm = values.iter().map(|x| x * x).sum::<f32>().sqrt();
    if !norm.is_finite() || norm <= f32::EPSILON {
        return Err("local Ollama returned a zero or non-finite document embedding".into());
    }
    for value in values {
        *value /= norm;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
