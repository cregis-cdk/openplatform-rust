mod common;

use std::time::{SystemTime, UNIX_EPOCH};

use hmac::{Hmac, Mac};
use serde_json::{json, Map, Value};
use sha2::Sha256;

use common::{test_config, TEST_APP_ID, TEST_APP_SECRET};
use openplatform_sdk::{
    CallbackHeaders, CallbackRequest, CallbackService, CregisCdkClient, Error, ErrorCode, SdkConfig,
    VerifySignatureParams,
};

const TIMESTAMP: &str = "1713600000000";
const EVENT: &str = "transaction.completed";

type HmacSha256 = Hmac<Sha256>;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Independent implementation of Node's callback `buildSignature`.
fn node_build_signature(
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
        sign_data.push_str(&openplatform_sdk::md5(&node_sorted_json(data)));
    }
    let mut mac = HmacSha256::new_from_slice(app_secret.as_bytes()).unwrap();
    mac.update(sign_data.as_bytes());
    hex(&mac.finalize().into_bytes())
}

/// Node `callback.service.ts` `sortObjectKeys`: sorts object keys but keeps
/// `null` values (unlike request signing's `sortKeys`).
fn node_sort_keys(value: &Value) -> Value {
    match value {
        Value::Array(items) => Value::Array(items.iter().map(node_sort_keys).collect()),
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut sorted = Map::new();
            for key in keys {
                sorted.insert(key.clone(), node_sort_keys(&map[key]));
            }
            Value::Object(sorted)
        }
        other => other.clone(),
    }
}

fn node_sorted_json(data: &Value) -> String {
    serde_json::to_string(&node_sort_keys(data)).unwrap()
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

fn client() -> CregisCdkClient {
    CregisCdkClient::new(test_config("http://127.0.0.1:1")).unwrap()
}

fn client_with_tolerance(tolerance_ms: u64) -> CregisCdkClient {
    let config = SdkConfig::builder()
        .base_url("http://127.0.0.1:1")
        .app_id(TEST_APP_ID)
        .app_secret(TEST_APP_SECRET)
        .callback_timestamp_tolerance_ms(tolerance_ms)
        .build()
        .unwrap();
    CregisCdkClient::new(config).unwrap()
}

fn make_request(
    data: Value,
    timestamp_ms: u64,
    event: Option<&str>,
    app_id: &str,
    app_secret: &str,
) -> CallbackRequest {
    let timestamp = timestamp_ms.to_string();
    let service = CallbackService::new();
    let signature = service.build_signature(app_secret, app_id, &timestamp, event, Some(&data));
    CallbackRequest::from_parts(
        Some(app_id),
        Some(&timestamp),
        event,
        Some(&format!("sha256={signature}")),
        data,
    )
}

// ============ CallbackService ============

#[test]
fn build_signature_matches_independent_implementation() {
    let service = CallbackService::new();
    let data = json!({ "taskId": "T-1", "amount": "100" });

    assert_eq!(
        service.build_signature(TEST_APP_SECRET, TEST_APP_ID, TIMESTAMP, None, None),
        node_build_signature(TEST_APP_SECRET, TEST_APP_ID, TIMESTAMP, None, None)
    );
    assert_eq!(
        service.build_signature(TEST_APP_SECRET, TEST_APP_ID, TIMESTAMP, Some(EVENT), None),
        node_build_signature(TEST_APP_SECRET, TEST_APP_ID, TIMESTAMP, Some(EVENT), None)
    );
    assert_eq!(
        service.build_signature(
            TEST_APP_SECRET,
            TEST_APP_ID,
            TIMESTAMP,
            Some(EVENT),
            Some(&data)
        ),
        node_build_signature(
            TEST_APP_SECRET,
            TEST_APP_ID,
            TIMESTAMP,
            Some(EVENT),
            Some(&data)
        )
    );
}

#[test]
fn build_signature_event_data_ordering_is_stable() {
    let service = CallbackService::new();
    let a = json!({ "taskId": "T-1", "nested": { "b": 2, "a": 1 }, "amount": "100" });
    let b = json!({ "amount": "100", "nested": { "a": 1, "b": 2 }, "taskId": "T-1" });
    assert_eq!(
        service.build_signature(
            TEST_APP_SECRET,
            TEST_APP_ID,
            TIMESTAMP,
            Some(EVENT),
            Some(&a)
        ),
        service.build_signature(
            TEST_APP_SECRET,
            TEST_APP_ID,
            TIMESTAMP,
            Some(EVENT),
            Some(&b)
        )
    );
}

#[test]
fn build_signature_keeps_nulls_and_normalizes_integral_floats() {
    let service = CallbackService::new();
    // Nulls participate in the callback digest (Node sortObjectKeys keeps them).
    let with_null = json!({ "a": null, "b": 1 });
    assert_eq!(
        service.build_signature(
            TEST_APP_SECRET,
            TEST_APP_ID,
            TIMESTAMP,
            None,
            Some(&with_null)
        ),
        node_build_signature(
            TEST_APP_SECRET,
            TEST_APP_ID,
            TIMESTAMP,
            None,
            Some(&with_null)
        )
    );
    // 100.0 is stringified as 100, matching JSON.stringify.
    assert_eq!(
        service.build_signature(
            TEST_APP_SECRET,
            TEST_APP_ID,
            TIMESTAMP,
            None,
            Some(&json!({ "amount": 100.0 }))
        ),
        service.build_signature(
            TEST_APP_SECRET,
            TEST_APP_ID,
            TIMESTAMP,
            None,
            Some(&json!({ "amount": 100 }))
        )
    );
}

#[test]
fn build_signature_empty_event_is_treated_as_absent() {
    let service = CallbackService::new();
    assert_eq!(
        service.build_signature(TEST_APP_SECRET, TEST_APP_ID, TIMESTAMP, Some(""), None),
        service.build_signature(TEST_APP_SECRET, TEST_APP_ID, TIMESTAMP, None, None)
    );
}

#[test]
fn verify_signature_accepts_valid_and_rejects_invalid() {
    let service = CallbackService::new();
    let signature =
        service.build_signature(TEST_APP_SECRET, TEST_APP_ID, TIMESTAMP, Some(EVENT), None);

    assert!(service.verify_signature(&VerifySignatureParams {
        app_secret: TEST_APP_SECRET,
        app_id: TEST_APP_ID,
        event: Some(EVENT),
        timestamp: TIMESTAMP,
        signature: &signature,
        data: None,
    }));

    // Invalid signature.
    assert!(!service.verify_signature(&VerifySignatureParams {
        app_secret: TEST_APP_SECRET,
        app_id: TEST_APP_ID,
        event: Some(EVENT),
        timestamp: TIMESTAMP,
        signature: "invalid-signature-hex",
        data: None,
    }));

    // Wrong secret.
    let wrong_secret =
        service.build_signature("wrong-secret", TEST_APP_ID, TIMESTAMP, Some(EVENT), None);
    assert!(!service.verify_signature(&VerifySignatureParams {
        app_secret: TEST_APP_SECRET,
        app_id: TEST_APP_ID,
        event: Some(EVENT),
        timestamp: TIMESTAMP,
        signature: &wrong_secret,
        data: None,
    }));

    // Tampered data.
    let data = json!({ "taskId": "T-1", "amount": "100" });
    let signature = service.build_signature(
        TEST_APP_SECRET,
        TEST_APP_ID,
        TIMESTAMP,
        Some(EVENT),
        Some(&data),
    );
    let tampered = json!({ "taskId": "T-1", "amount": "999" });
    assert!(service.verify_signature(&VerifySignatureParams {
        app_secret: TEST_APP_SECRET,
        app_id: TEST_APP_ID,
        event: Some(EVENT),
        timestamp: TIMESTAMP,
        signature: &signature,
        data: Some(&data),
    }));
    assert!(!service.verify_signature(&VerifySignatureParams {
        app_secret: TEST_APP_SECRET,
        app_id: TEST_APP_ID,
        event: Some(EVENT),
        timestamp: TIMESTAMP,
        signature: &signature,
        data: Some(&tampered),
    }));
}

#[test]
fn headers_from_pairs_is_case_insensitive() {
    let headers = CallbackHeaders::from_pairs([
        ("X-App-Id", TEST_APP_ID),
        ("x-timestamp", "123"),
        ("X-Event", EVENT),
        ("X-Signature", "sha256=abc"),
        ("Content-Type", "application/json"),
    ]);
    assert_eq!(headers.app_id.as_deref(), Some(TEST_APP_ID));
    assert_eq!(headers.timestamp.as_deref(), Some("123"));
    assert_eq!(headers.event.as_deref(), Some(EVENT));
    assert_eq!(headers.signature.as_deref(), Some("sha256=abc"));
}

// ============ CregisCdkClient callback verification ============

#[test]
fn verify_callback_accepts_valid_request() {
    let client = client();
    let data = json!({ "unitId": 123, "orderId": "ORD-001" });
    let request = make_request(data.clone(), now_ms(), None, TEST_APP_ID, TEST_APP_SECRET);

    let verified = client.verify_callback(&request).unwrap();
    assert_eq!(verified.payload, data);
    assert_eq!(verified.event, None);
}

#[test]
fn verify_callback_passes_event() {
    let client = client();
    let data = json!({ "unitId": 123, "txHash": "0xabc" });
    let request = make_request(
        data.clone(),
        now_ms(),
        Some(EVENT),
        TEST_APP_ID,
        TEST_APP_SECRET,
    );

    let verified = client.verify_callback(&request).unwrap();
    assert_eq!(verified.payload, data);
    assert_eq!(verified.event.as_deref(), Some(EVENT));
}

#[test]
fn verify_callback_accepts_signature_without_sha256_prefix() {
    let client = client();
    let data = json!({ "unitId": 1 });
    let timestamp = now_ms().to_string();
    let signature = CallbackService::new().build_signature(
        TEST_APP_SECRET,
        TEST_APP_ID,
        &timestamp,
        None,
        Some(&data),
    );
    let request = CallbackRequest::from_parts(
        Some(TEST_APP_ID),
        Some(&timestamp),
        None,
        Some(&signature),
        data,
    );
    assert!(client.verify_callback(&request).is_ok());
}

#[test]
fn verify_callback_rejects_invalid_signature() {
    let client = client();
    let mut request = make_request(
        json!({ "unitId": 1 }),
        now_ms(),
        None,
        TEST_APP_ID,
        TEST_APP_SECRET,
    );
    request.headers.signature = Some("sha256=invalid".into());

    let err = client.verify_callback(&request).unwrap_err();
    assert!(matches!(err, Error::Signature(_)));
    assert_eq!(err.code(), ErrorCode::SignatureInvalid);
    assert!(err.message().contains("Invalid callback signature"));
}

#[test]
fn verify_callback_rejects_missing_headers() {
    let client = client();
    for missing in ["app_id", "timestamp", "signature"] {
        let mut request = make_request(
            json!({ "unitId": 1 }),
            now_ms(),
            None,
            TEST_APP_ID,
            TEST_APP_SECRET,
        );
        match missing {
            "app_id" => request.headers.app_id = None,
            "timestamp" => request.headers.timestamp = None,
            "signature" => request.headers.signature = Some("sha256=".into()),
            _ => unreachable!(),
        }
        let err = client.verify_callback(&request).unwrap_err();
        assert_eq!(err.code(), ErrorCode::SignatureInvalid);
        assert!(err
            .message()
            .contains("Missing required signature, timestamp or appId headers"));
    }
}

#[test]
fn verify_callback_rejects_tampered_data() {
    let client = client();
    let timestamp = now_ms();
    let signed_data = json!({ "taskId": "TSK-001" });
    let signature = CallbackService::new().build_signature(
        TEST_APP_SECRET,
        TEST_APP_ID,
        &timestamp.to_string(),
        None,
        Some(&signed_data),
    );
    let request = CallbackRequest::from_parts(
        Some(TEST_APP_ID),
        Some(&timestamp.to_string()),
        None,
        Some(&format!("sha256={signature}")),
        json!({ "taskId": "TSK-999" }),
    );
    let err = client.verify_callback(&request).unwrap_err();
    assert_eq!(err.code(), ErrorCode::SignatureInvalid);
}

#[test]
fn verify_callback_rejects_wrong_app_id() {
    let client = client();
    let other_app_id = "22222222-2222-4222-8222-222222222222";
    let request = make_request(
        json!({ "unitId": 1 }),
        now_ms(),
        None,
        other_app_id,
        TEST_APP_SECRET,
    );
    let err = client.verify_callback(&request).unwrap_err();
    assert_eq!(err.code(), ErrorCode::SignatureInvalid);
    assert!(err.message().contains("appId"));
}

#[test]
fn verify_callback_rejects_stale_timestamp() {
    let client = client();
    let stale = now_ms() - 10 * 60 * 1000;
    let request = make_request(
        json!({ "unitId": 1 }),
        stale,
        None,
        TEST_APP_ID,
        TEST_APP_SECRET,
    );
    let err = client.verify_callback(&request).unwrap_err();
    assert_eq!(err.code(), ErrorCode::SignatureInvalid);
    assert!(err.message().contains("timestamp"));
}

#[test]
fn verify_callback_rejects_non_numeric_timestamp() {
    let client = client();
    let mut request = make_request(
        json!({ "unitId": 1 }),
        now_ms(),
        None,
        TEST_APP_ID,
        TEST_APP_SECRET,
    );
    request.headers.timestamp = Some("not-a-number".into());
    let err = client.verify_callback(&request).unwrap_err();
    assert_eq!(err.code(), ErrorCode::SignatureInvalid);
    assert!(err.message().contains("timestamp"));
}

#[test]
fn verify_callback_honours_custom_tolerance() {
    let client = client_with_tolerance(15 * 60 * 1000);
    let ten_minutes_ago = now_ms() - 10 * 60 * 1000;
    let request = make_request(
        json!({ "unitId": 1 }),
        ten_minutes_ago,
        None,
        TEST_APP_ID,
        TEST_APP_SECRET,
    );
    assert!(client.verify_callback(&request).is_ok());
}

#[test]
fn verify_callback_tolerance_zero_disables_replay_window() {
    let client = client_with_tolerance(0);
    let long_ago = now_ms() - 24 * 60 * 60 * 1000;
    let request = make_request(
        json!({ "unitId": 1 }),
        long_ago,
        None,
        TEST_APP_ID,
        TEST_APP_SECRET,
    );
    assert!(client.verify_callback(&request).is_ok());
}

#[test]
fn on_callback_dispatches_after_verification() {
    let client = client();
    let data = json!({ "unitId": 123, "orderId": "ORD-001" });
    let request = make_request(
        data.clone(),
        now_ms(),
        Some(EVENT),
        TEST_APP_ID,
        TEST_APP_SECRET,
    );

    let mut called = false;
    let mut seen_payload = Value::Null;
    let mut seen_event: Option<String> = None;
    client
        .on_callback(&request, |payload, event| {
            called = true;
            seen_payload = payload.clone();
            seen_event = event.map(str::to_string);
        })
        .unwrap();

    assert!(called);
    assert_eq!(seen_payload, data);
    assert_eq!(seen_event.as_deref(), Some(EVENT));
}

#[test]
fn on_callback_does_not_call_handler_when_invalid() {
    let client = client();
    let mut request = make_request(
        json!({ "unitId": 1 }),
        now_ms(),
        None,
        TEST_APP_ID,
        TEST_APP_SECRET,
    );
    request.headers.signature = Some("sha256=invalid".into());

    let mut called = false;
    let result = client.on_callback(&request, |_, _| {
        called = true;
    });
    assert!(result.is_err());
    assert!(!called);
}
