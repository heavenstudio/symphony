use super::*;
use std::io::{BufRead, BufReader, Read};
use std::net::TcpListener;
use std::thread::{self, JoinHandle};

#[test]
fn inputs_use_reader_text_and_sample_the_entire_document() {
    let markup = "---\nhidden: metadata\n---\n# Guide\n\n## A *head*\n\n[Labels](https://example.com/secret) and `inline`.\n\n~~~\ncodebits\n~~~\n<!-- comment -->";
    let samples = passages("Guide", markup);
    assert_eq!(samples.len(), 2);
    assert_eq!(
        samples[0].split_whitespace().collect::<Vec<_>>(),
        ["Guide.", "A", "head"]
    );
    assert!(samples[1].contains("Labels") && samples[1].contains("inline"));
    for missing in ["metadata", "secret", "codebits", "comment"] {
        assert!(samples.iter().all(|text| !text.contains(missing)));
    }
    let long = (0..1000)
        .map(|i| format!("w{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    let samples = passages("Guide", &long);
    assert_eq!(samples.len(), BODY_PASSAGES);
    assert!(samples[0].split_whitespace().any(|word| word == "w0"));
    assert!(samples[BODY_PASSAGES - 1].ends_with("w999"));
    assert!(samples[2].split_whitespace().any(|word| word == "w510"));
    assert_eq!(passages("Title", ""), ["Title"]);
    assert_eq!(passages("", ""), ["Untitled document"]);
    assert!(passages("文", &"字".repeat(10000))[0].chars().count() < 100);
}

fn mock(responses: Vec<Value>) -> (Encoder, JoinHandle<Vec<(String, Value)>>) {
    mock_status("200 OK", responses)
}

fn mock_status(
    status: &'static str,
    responses: Vec<Value>,
) -> (Encoder, JoinHandle<Vec<(String, Value)>>) {
    let socket = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port();
    let handle = thread::spawn(move || {
        let mut calls = Vec::new();
        for response in responses {
            let (mut stream, _) = socket.accept().unwrap();
            let mut reader = BufReader::new(&mut stream);
            let mut header = String::new();
            reader.read_line(&mut header).unwrap();
            let route = header.split_whitespace().nth(1).unwrap().to_owned();
            let mut length = 0;
            loop {
                header.clear();
                assert_ne!(reader.read_line(&mut header).unwrap(), 0);
                if header == "\r\n" {
                    break;
                }
                if let Some((name, value)) = header.split_once(':')
                    && name.eq_ignore_ascii_case("Content-Length")
                {
                    length = value.trim().parse().unwrap();
                }
            }
            let mut bytes = vec![0; length];
            reader.read_exact(&mut bytes).unwrap();
            let body = if length > 0 {
                serde_json::from_slice(&bytes).unwrap()
            } else {
                Value::Null
            };
            calls.push((route, body));
            let json = response.to_string();
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json}",
                json.len()
            )
            .unwrap();
        }
        calls
    });
    (Encoder { port }, handle)
}

fn tags(digest: &str) -> Value {
    json!({"models":[{"name":MODEL,"digest":digest}]})
}

#[test]
fn only_a_matching_local_manifest_can_name_this_cache() {
    assert!(VERSION.contains(DIGEST));
    let (encoder, server) = mock(vec![
        tags("other-digest"),
        json!({"models":[]}),
        tags(DIGEST),
    ]);
    assert!(encoder.verify().unwrap_err().contains("other-digest"));
    assert!(encoder.verify().unwrap_err().contains("ollama pull"));
    encoder.verify().unwrap();
    assert!(
        server
            .join()
            .unwrap()
            .iter()
            .all(|(route, body)| route == "/api/tags" && body.is_null())
    );
}

fn unit(index: usize, length: f32) -> Vec<f32> {
    let mut vector = vec![0.; DIMENSIONS];
    vector[index] = length;
    vector
}

#[test]
fn batches_keep_input_order_normalize_and_pool_each_documents_passages() {
    let rows: Vec<_> = (0..BATCH_SIZE).map(|i| unit(i, 2.)).collect();
    let (encoder, server) = mock(vec![
        json!({"model":MODEL,"embeddings":rows}),
        json!({"model":MODEL,"embeddings":[unit(20,4.)]}),
        tags(DIGEST),
    ]);
    let mut docs = vec![("Title".into(), "# Title\n## Section\nBody".into())];
    docs.extend((0..BATCH_SIZE - 1).map(|i| (format!("Page {i}"), "Text".into())));
    let result = encoder.encode(&docs).unwrap();
    assert_eq!(result.len(), BATCH_SIZE);
    for value in &result[0][..2] {
        assert!((value - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5);
    }
    assert_eq!(result[1], unit(2, 1.));
    assert_eq!(result.last().unwrap(), &unit(20, 1.));
    let calls = server.join().unwrap();
    assert_eq!(calls.len(), 3);
    assert_eq!(calls[0].0, "/api/embed");
    assert_eq!(calls[0].1["options"]["num_gpu"], 0);
    assert_eq!(calls[0].1["input"].as_array().unwrap().len(), BATCH_SIZE);
    assert_eq!(calls[1].1["input"].as_array().unwrap().len(), 1);
    assert_eq!(calls[2].0, "/api/tags");
}

#[test]
fn rejects_incomplete_vectors_and_a_model_replaced_midrun() {
    for (reply, expected) in [
        (
            json!({"model":"other","embeddings":[unit(0,1.)]}),
            "model or passage count",
        ),
        (
            json!({"model":MODEL,"embeddings":[]}),
            "model or passage count",
        ),
        (json!({"model":MODEL,"embeddings":[[1.]]}), "dimensions"),
        (
            json!({"model":MODEL,"embeddings":[unit(0,0.)]}),
            "zero or non-finite",
        ),
    ] {
        let (encoder, server) = mock(vec![reply]);
        assert!(
            encoder
                .encode(&[("Title".into(), String::new())])
                .unwrap_err()
                .contains(expected)
        );
        server.join().unwrap();
    }
    assert!(normalize(&mut [f32::NAN]).is_err());
    let (encoder, server) = mock(vec![
        json!({"model":MODEL,"embeddings":[unit(0,1.)]}),
        tags("replacement"),
    ]);
    assert!(
        encoder
            .encode(&[("Title".into(), String::new())])
            .unwrap_err()
            .contains("replacement")
    );
    server.join().unwrap();
}

#[test]
fn malformed_and_failed_provider_responses_identify_the_endpoint_and_cause() {
    let (encoder, server) = mock(vec![json!({"other":[]})]);
    let error = encoder.verify().unwrap_err();
    assert!(error.contains("/api/tags") && error.contains("missing field"));
    server.join().unwrap();
    let (encoder, server) = mock_status(
        "503 Service Unavailable",
        vec![json!({"error":"runner unavailable"}), Value::Null],
    );
    assert_eq!(
        encoder.verify().unwrap_err(),
        "local Ollama /api/tags: runner unavailable"
    );
    assert!(encoder.verify().unwrap_err().contains("503"));
    server.join().unwrap();
}

#[test]
fn contradictory_passages_cannot_produce_an_invalid_cached_vector() {
    let (encoder, server) = mock(vec![
        json!({"model": MODEL, "embeddings": [unit(0,1.),unit(0,-1.)]}),
        tags(DIGEST),
    ]);
    let error = encoder
        .encode(&[("A".into(), "## Section\nText".into())])
        .unwrap_err();
    assert!(error.contains("zero or non-finite"));
    server.join().unwrap();
}
