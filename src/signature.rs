//! Signature utilities.
//!
//! Implements the message signature algorithm for API authentication, matching
//! the Node.js SDK `signature.ts` and the Java SDK `Signer` exactly.
//!
//! Basic:    `MD5(appSecret + appId + timestamp + nonce + MD5(sortedBusinessJSON))`
//! Resource: `MD5(appSecret + appId + authorizationId + timestamp + nonce + MD5(sortedBusinessJSON))`

use std::cmp::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

use md5::{Digest, Md5};
use rand::Rng;
use serde_json::{Map, Value};

use crate::types::{BasicInfo, BasicInfoWithAuthorization};

const NONCE_CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const NONCE_LENGTH: usize = 32;

/// Signature type selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignatureType {
    /// Basic signature for OAuth endpoints.
    Basic,
    /// Resource signature for third-party endpoints (includes `authorizationId`).
    Resource,
}

impl SignatureType {
    /// Lowercase name (`basic` / `resource`).
    pub fn as_str(&self) -> &'static str {
        match self {
            SignatureType::Basic => "basic",
            SignatureType::Resource => "resource",
        }
    }
}

/// Calculate the MD5 hash of a UTF-8 string, returned as 32 lowercase hex chars.
pub fn md5(input: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(input.as_bytes());
    hex_encode(&hasher.finalize())
}

pub(crate) fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

/// Compare two strings in JavaScript `Array.prototype.sort()` order (UTF-16
/// code units), as the gateway and Node.js SDK do.
pub(crate) fn cmp_js_keys(a: &str, b: &str) -> Ordering {
    let mut ai = a.encode_utf16();
    let mut bi = b.encode_utf16();
    loop {
        match (ai.next(), bi.next()) {
            (Some(x), Some(y)) => match x.cmp(&y) {
                Ordering::Equal => continue,
                ord => return ord,
            },
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (None, None) => return Ordering::Equal,
        }
    }
}

/// Normalize JSON primitives the way `JSON.stringify` does for whole-number
/// floats (`100.0` → `100`).
pub(crate) fn normalize_primitive(value: &Value) -> Value {
    match value {
        Value::Number(number) => {
            if number.is_f64() {
                if let Some(f) = number.as_f64() {
                    // JS safe-integer range: |n| <= 2^53 - 1.
                    if f.is_finite()
                        && f.fract() == 0.0
                        && (-9_007_199_254_740_991.0..=9_007_199_254_740_991.0).contains(&f)
                    {
                        return Value::Number((f as i64).into());
                    }
                }
            }
            value.clone()
        }
        other => other.clone(),
    }
}

/// Recursively sort object keys alphabetically, recursing into nested objects
/// and arrays, mirroring Node.js `sortKeys`.
///
/// - Array elements keep their order (array order is meaningful), but objects
///   inside arrays are key-sorted too.
/// - `null` values are dropped from objects (Node checks
///   `value !== null && value !== undefined`).
/// - A `null` array element or top-level `null` becomes `{}` (Node maps every
///   array item through `sortKeys`, and `sortKeys(null)` returns `{}`).
pub fn sort_keys(value: &Value) -> Value {
    match value {
        Value::Null => Value::Object(Map::new()),
        Value::Array(items) => Value::Array(items.iter().map(sort_keys).collect()),
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|a, b| cmp_js_keys(a, b));
            let mut sorted = Map::new();
            for key in keys {
                let item = &map[key];
                if item.is_null() {
                    continue;
                }
                sorted.insert(key.clone(), sort_keys(item));
            }
            Value::Object(sorted)
        }
        other => normalize_primitive(other),
    }
}

/// Serialize the business payload to compact JSON with sorted keys
/// (equivalent to Node `JSON.stringify(sortKeys(obj ? obj : {}))`).
pub fn serialize_with_sorted_keys(business: &Value) -> String {
    let sorted = sort_keys(business);
    serde_json::to_string(&sorted).unwrap_or_else(|_| "{}".to_string())
}

/// Calculate the signature for Basic endpoints (`/oauth/*`, merchant register
/// without authorization).
///
/// `signature = MD5(appSecret + appId + timestamp + nonce + MD5(sortedBusinessJSON))`
pub fn calculate_basic_signature(
    app_id: &str,
    app_secret: &str,
    timestamp: i64,
    nonce: &str,
    business: &Value,
) -> String {
    let serialized_business = serialize_with_sorted_keys(business);
    let business_md5 = md5(&serialized_business);
    let sign_string = format!("{app_id}{timestamp}{nonce}{business_md5}");
    md5(&format!("{app_secret}{sign_string}"))
}

/// Calculate the signature for Resource endpoints (`/third-party/*`).
///
/// `signature = MD5(appSecret + appId + authorizationId + timestamp + nonce + MD5(sortedBusinessJSON))`
pub fn calculate_resource_signature(
    app_id: &str,
    app_secret: &str,
    authorization_id: &str,
    timestamp: i64,
    nonce: &str,
    business: &Value,
) -> String {
    let serialized_business = serialize_with_sorted_keys(business);
    let business_md5 = md5(&serialized_business);
    let sign_string = format!("{app_id}{authorization_id}{timestamp}{nonce}{business_md5}");
    md5(&format!("{app_secret}{sign_string}"))
}

/// Generate a random 32-character alphanumeric nonce (CSPRNG).
pub fn generate_nonce() -> String {
    generate_nonce_with_length(NONCE_LENGTH)
}

/// Generate a random alphanumeric nonce of the given length (CSPRNG).
pub fn generate_nonce_with_length(length: usize) -> String {
    let mut rng = rand::rngs::OsRng;
    let mut result = String::with_capacity(length);
    for _ in 0..length {
        let index = rng.gen_range(0..NONCE_CHARS.len());
        result.push(NONCE_CHARS[index] as char);
    }
    result
}

/// Current Unix timestamp in seconds.
pub fn get_timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

/// Validate UUID format (version 1-5, RFC 4122 variant), mirroring the Node.js
/// `isValidUUID` regex.
pub fn is_valid_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (index, &byte) in bytes.iter().enumerate() {
        let valid = match index {
            8 | 13 | 18 | 23 => byte == b'-',
            14 => matches!(byte, b'1'..=b'5'),
            19 => matches!(byte, b'8' | b'9' | b'a' | b'b' | b'A' | b'B'),
            _ => byte.is_ascii_hexdigit(),
        };
        if !valid {
            return false;
        }
    }
    true
}

/// Build the `basic` object for a Basic-signed request.
pub fn build_basic_info(
    app_id: &str,
    app_secret: &str,
    timestamp: i64,
    nonce: &str,
    business: &Value,
) -> BasicInfo {
    BasicInfo {
        app_id: app_id.to_string(),
        timestamp,
        nonce: nonce.to_string(),
        signature: calculate_basic_signature(app_id, app_secret, timestamp, nonce, business),
    }
}

/// Build the `basic` object for a Resource-signed request.
pub fn build_basic_info_with_authorization(
    app_id: &str,
    app_secret: &str,
    authorization_id: &str,
    timestamp: i64,
    nonce: &str,
    business: &Value,
) -> BasicInfoWithAuthorization {
    BasicInfoWithAuthorization {
        app_id: app_id.to_string(),
        timestamp,
        nonce: nonce.to_string(),
        signature: calculate_resource_signature(
            app_id,
            app_secret,
            authorization_id,
            timestamp,
            nonce,
            business,
        ),
        authorization_id: authorization_id.to_string(),
    }
}

/// Verify a timestamp is within tolerance of now (default 5 minutes in Node).
pub fn is_timestamp_valid(timestamp: i64, tolerance_seconds: i64) -> bool {
    let diff = (get_timestamp() as i128 - timestamp as i128).abs();
    diff <= tolerance_seconds as i128
}
