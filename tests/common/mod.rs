#![allow(dead_code)]

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde_json::{json, Value};

pub const TEST_APP_ID: &str = "00000000-0000-4000-8000-000000000000";
pub const TEST_APP_SECRET: &str = "test-app-secret";
pub const TEST_AUTHORIZATION_ID: &str = "11111111-1111-4111-8111-111111111111";

pub fn test_config(base_url: &str) -> openplatform_sdk::SdkConfig {
    openplatform_sdk::SdkConfig::builder()
        .base_url(base_url)
        .app_id(TEST_APP_ID)
        .app_secret(TEST_APP_SECRET)
        .build()
        .expect("valid test config")
}

#[derive(Debug, Clone)]
pub struct RecordedRequest {
    pub method: String,
    pub path: String,
    pub headers: HashMap<String, String>,
    pub body: Value,
}

#[derive(Debug, Clone)]
pub struct MockResponse {
    pub status: u16,
    pub body: String,
    pub delay: Option<Duration>,
}

impl MockResponse {
    pub fn json(status: u16, body: impl Into<String>) -> Self {
        Self {
            status,
            body: body.into(),
            delay: None,
        }
    }

    pub fn with_delay(mut self, delay: Duration) -> Self {
        self.delay = Some(delay);
        self
    }
}

/// `{"code":0,"message":"ok","data":<data>}` with HTTP 200.
pub fn ok_envelope(data: Value) -> MockResponse {
    MockResponse::json(
        200,
        json!({ "code": 0, "message": "ok", "data": data }).to_string(),
    )
}

/// Error envelope with the given HTTP status.
pub fn error_envelope(
    status: u16,
    code: i64,
    message: &str,
    trace_id: Option<&str>,
) -> MockResponse {
    let mut body = json!({ "code": code, "message": message });
    if let Some(trace_id) = trace_id {
        body["traceId"] = json!(trace_id);
    }
    MockResponse::json(status, body.to_string())
}

/// Tiny HTTP/1.1 mock server backed by `std::net::TcpListener`.
///
/// Serves the given responses in order (one per accepted connection) and
/// records every request it receives.
pub struct MockServer {
    addr: SocketAddr,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
    _handle: JoinHandle<()>,
}

impl MockServer {
    pub fn start(responses: Vec<MockResponse>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
        let addr = listener.local_addr().expect("mock server local addr");
        let requests = Arc::new(Mutex::new(Vec::new()));
        let requests_for_thread = Arc::clone(&requests);
        let handle = thread::spawn(move || {
            for response in responses {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                if let Some(recorded) = read_request(&mut stream) {
                    requests_for_thread.lock().unwrap().push(recorded);
                }
                if let Some(delay) = response.delay {
                    thread::sleep(delay);
                }
                let body = response.body;
                let payload = format!(
                    "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    response.status,
                    reason_phrase(response.status),
                    body.len(),
                    body
                );
                let _ = stream.write_all(payload.as_bytes());
                let _ = stream.flush();
            }
        });
        Self {
            addr,
            requests,
            _handle: handle,
        }
    }

    pub fn base_url(&self) -> String {
        format!("http://{}", self.addr)
    }

    pub fn requests(&self) -> Vec<RecordedRequest> {
        self.requests.lock().unwrap().clone()
    }

    pub fn request(&self, index: usize) -> RecordedRequest {
        self.requests()
            .get(index)
            .cloned()
            .unwrap_or_else(|| panic!("missing recorded request at index {index}"))
    }
}

fn read_request(stream: &mut TcpStream) -> Option<RecordedRequest> {
    let mut buffer = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        match stream.read(&mut byte) {
            Ok(0) => return None,
            Ok(_) => {
                buffer.push(byte[0]);
                if buffer.len() >= 4 && buffer[buffer.len() - 4..] == *b"\r\n\r\n" {
                    break;
                }
                if buffer.len() > 1024 * 1024 {
                    return None;
                }
            }
            Err(_) => return None,
        }
    }

    let header_text = String::from_utf8_lossy(&buffer).into_owned();
    let mut lines = header_text.split("\r\n");
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("").to_string();

    let mut headers = HashMap::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
        }
    }

    let content_length = headers
        .get("content-length")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body_bytes = vec![0u8; content_length];
    if content_length > 0 && stream.read_exact(&mut body_bytes).is_err() {
        return None;
    }
    let body = if body_bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&body_bytes).unwrap_or(Value::Null)
    };

    Some(RecordedRequest {
        method,
        path,
        headers,
        body,
    })
}

fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "Status",
    }
}
