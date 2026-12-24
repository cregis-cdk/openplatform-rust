//! Callback signature verification.
//!
//! Handles HMAC-SHA256 signature verification for callback messages pushed from
//! the Cregis platform, mirroring the Node.js SDK `callback.service.ts`.
//!
//! Signature algorithm:
//! - With event + data:    `HMAC-SHA256(appSecret, appId + "." + event + "." + timestamp + "." + md5(sortedJSON(data)))`
//! - Without event + data: `HMAC-SHA256(appSecret, appId + "." + timestamp + "." + md5(sortedJSON(data)))`

use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::Sha256;

use crate::signature::{cmp_js_keys, hex_encode, md5, normalize_primitive};

type HmacSha256 = Hmac<Sha256>;

/// Callback payload — pure business data (metadata lives in request headers).
pub type CallbackPayload = Value;

/// Common callback event names pushed by the platform.
pub mod callback_event {
    pub const AUTHORIZATION_CREATED: &str = "authorization.created";
    pub const AUTHORIZATION_REVOKED: &str = "authorization.revoked";
    pub const AUTHORIZATION_EXPIRED: &str = "authorization.expired";
    pub const TRANSACTION_COMPLETED: &str = "transaction.completed";
    pub const TRANSACTION_FAILED: &str = "transaction.failed";
}

/// Parameters for callback signature verification.
#[derive(Debug, Clone, Copy)]
pub struct VerifySignatureParams<'a> {
    /// Application secret key.
    pub app_secret: &'a str,
    /// Application ID (UUID).
    pub app_id: &'a str,
    /// Event type (present for global Application callbacks, absent for
    /// business parameter callbacks).
    pub event: Option<&'a str>,
    /// Unix timestamp in milliseconds (string).
    pub timestamp: &'a str,
    /// HMAC-SHA256 signature in hex format.
    pub signature: &'a str,
    /// Event data payload (participates in signature for integrity).
    pub data: Option<&'a Value>,
}

/// Callback headers extracted from the incoming HTTP request.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CallbackHeaders {
    #[serde(rename = "x-app-id")]
    pub app_id: Option<String>,
    #[serde(rename = "x-timestamp")]
    pub timestamp: Option<String>,
    #[serde(rename = "x-event")]
    pub event: Option<String>,
    #[serde(rename = "x-signature")]
    pub signature: Option<String>,
}

impl CallbackHeaders {
    /// Build callback headers from any `(name, value)` header pairs, matching
    /// header names case-insensitively (`X-App-Id`, `x-app-id`, …).
    pub fn from_pairs<I, K, V>(pairs: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: Into<String>,
    {
        let mut headers = Self::default();
        for (name, value) in pairs {
            let name = name.as_ref().to_ascii_lowercase();
            let value = value.into();
            match name.as_str() {
                "x-app-id" => headers.app_id = Some(value),
                "x-timestamp" => headers.timestamp = Some(value),
                "x-event" => headers.event = Some(value),
                "x-signature" => headers.signature = Some(value),
                _ => {}
            }
        }
        headers
    }
}

/// HTTP callback request: metadata in headers, business data in body.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct CallbackRequest {
    #[serde(default)]
    pub headers: CallbackHeaders,
    #[serde(default)]
    pub body: CallbackPayload,
}

impl CallbackRequest {
    /// Create a callback request from parsed headers and body.
    pub fn new(headers: CallbackHeaders, body: CallbackPayload) -> Self {
        Self { headers, body }
    }

    /// Create a callback request from individual header values and body.
    pub fn from_parts(
        app_id: Option<&str>,
        timestamp: Option<&str>,
        event: Option<&str>,
        signature: Option<&str>,
        body: CallbackPayload,
    ) -> Self {
        Self {
            headers: CallbackHeaders {
                app_id: app_id.map(str::to_string),
                timestamp: timestamp.map(str::to_string),
                event: event.map(str::to_string),
                signature: signature.map(str::to_string),
            },
            body,
        }
    }
}

/// The result of a successful callback verification.
#[derive(Debug, Clone, PartialEq)]
pub struct VerifiedCallback {
    /// Verified callback body (business data).
    pub payload: CallbackPayload,
    /// Event name from `X-Event`, when present.
    pub event: Option<String>,
}

/// Callback Service for signature verification.
#[derive(Debug, Clone, Copy, Default)]
pub struct CallbackService;

impl CallbackService {
    /// Create a callback service.
    pub fn new() -> Self {
        Self
    }

    /// Verify a callback signature using HMAC-SHA256 (constant-time comparison).
    pub fn verify_signature(&self, params: &VerifySignatureParams<'_>) -> bool {
        let expected = self.build_signature(
            params.app_secret,
            params.app_id,
            params.timestamp,
            params.event,
            params.data,
        );
        constant_time_eq(expected.as_bytes(), params.signature.as_bytes())
    }

    /// Build a callback signature (useful for testing).
    pub fn build_signature(
        &self,
        app_secret: &str,
        app_id: &str,
        timestamp: &str,
        event: Option<&str>,
        data: Option<&Value>,
    ) -> String {
        let mut sign_data = String::from(app_id);
        if let Some(event) = event {
            if !event.is_empty() {
                sign_data.push('.');
                sign_data.push_str(event);
            }
        }
        sign_data.push('.');
        sign_data.push_str(timestamp);
        if let Some(data) = data {
            sign_data.push('.');
            sign_data.push_str(&build_data_digest(data));
        }
        hmac_sha256_hex(app_secret, &sign_data)
    }
}

/// Build a deterministic digest of the data payload: sorted-key JSON + MD5.
fn build_data_digest(data: &Value) -> String {
    let sorted = sort_object_keys(data);
    let json = serde_json::to_string(&sorted).unwrap_or_else(|_| "null".to_string());
    md5(&json)
}

/// Recursively sort object keys for deterministic JSON serialization, keeping
/// all values (including `null`) — matching Node.js `callback.service.ts`.
fn sort_object_keys(value: &Value) -> Value {
    match value {
        Value::Array(items) => Value::Array(items.iter().map(sort_object_keys).collect()),
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|a, b| cmp_js_keys(a, b));
            let mut sorted = Map::new();
            for key in keys {
                sorted.insert(key.clone(), sort_object_keys(&map[key]));
            }
            Value::Object(sorted)
        }
        other => normalize_primitive(other),
    }
}

fn hmac_sha256_hex(secret: &str, message: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .expect("HMAC-SHA256 accepts keys of any size");
    mac.update(message.as_bytes());
    hex_encode(&mac.finalize().into_bytes())
}

fn constant_time_eq(expected: &[u8], actual: &[u8]) -> bool {
    if expected.len() != actual.len() {
        return false;
    }
    let mut diff = 0u8;
    for (left, right) in expected.iter().zip(actual.iter()) {
        diff |= left ^ right;
    }
    diff == 0
}
