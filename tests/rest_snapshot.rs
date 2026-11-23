use opendex::realtime::SnapshotFetchContext;
use opendex::rest_snapshot::RestSnapshotSource;
use serde_json::json;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

#[test]
fn rest_snapshot_maps_topic_params_and_auth() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("addr");
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buffer = [0u8; 4096];
        let read = stream.read(&mut buffer).expect("read");
        let request = String::from_utf8_lossy(&buffer[..read]).to_string();
        let body = "{\"swaps\":[]}";
        let response = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        stream.write_all(response.as_bytes()).expect("write");
        request
    });

    let source = RestSnapshotSource::new(
        format!("http://{address}"),
        Some("jwt".into()),
        Some("key".into()),
        vec![],
        reqwest::blocking::Client::new(),
    );
    let result = source
        .fetch(
            Some("token_swaps"),
            &json!({"endCursor": "c1", "side": "BUY"}),
            &SnapshotFetchContext {
                topic: "token:SOL:pair:swaps".into(),
                sub_id: None,
                key_params: json!({"chain": "SOL", "address": "pair"}),
                reason: "initial".into(),
            },
        )
        .expect("snapshot");
    assert_eq!(result, json!({"swaps": []}));

    let request = handle.join().expect("join");
    assert!(
        request.starts_with("GET /v2/token/SOL/pair/swaps?"),
        "{request}"
    );
    assert!(request.contains("cursor=c1"), "{request}");
    assert!(request.contains("side=BUY"), "{request}");
    assert!(
        request
            .to_ascii_lowercase()
            .contains("authorization: bearer jwt"),
        "{request}"
    );
    assert!(
        request.to_ascii_lowercase().contains("x-api-key: key"),
        "{request}"
    );
}

#[test]
fn rest_snapshot_retries_retryable_status() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("addr");
    let handle = thread::spawn(move || {
        for attempt in 0..2 {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut buffer = [0u8; 4096];
            let read = stream.read(&mut buffer).expect("read");
            assert!(read > 0);
            let body = if attempt == 0 {
                "try again".to_string()
            } else {
                "{\"swaps\":[]}".to_string()
            };
            let status = if attempt == 0 {
                "503 Service Unavailable"
            } else {
                "200 OK"
            };
            let response = format!(
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).expect("write");
        }
    });

    let source = RestSnapshotSource::new(
        format!("http://{address}"),
        Some("jwt".into()),
        Some("key".into()),
        vec![],
        reqwest::blocking::Client::new(),
    );
    let result = source
        .fetch(
            Some("token_swaps"),
            &json!({}),
            &SnapshotFetchContext {
                topic: "token:SOL:pair:swaps".into(),
                sub_id: None,
                key_params: json!({"chain": "SOL", "address": "pair"}),
                reason: "initial".into(),
            },
        )
        .expect("snapshot");
    assert_eq!(result, json!({"swaps": []}));
    handle.join().expect("join");
}
