use serde_json::{json, Value};

use openplatform_sdk::{
    build_basic_info, build_basic_info_with_authorization, calculate_basic_signature,
    calculate_resource_signature, generate_nonce, generate_nonce_with_length, get_timestamp,
    is_timestamp_valid, is_valid_uuid, md5, serialize_with_sorted_keys, sort_keys, SignatureType,
};

const APP_ID: &str = "00000000-0000-4000-8000-000000000000";
const APP_SECRET: &str = "test-app-secret";
const AUTHORIZATION_ID: &str = "11111111-1111-4111-8111-111111111111";
const TIMESTAMP: i64 = 1_742_947_200;
const NONCE: &str = "abc123def456";

#[test]
fn md5_golden_values() {
    assert_eq!(md5("{}"), "99914b932bd37a50b983c5e7c90ae93b");
    assert_eq!(
        md5("{\"key\":\"value\"}"),
        "a7353f7cddce808de0032747a0b7be50"
    );
    assert_eq!(md5("").len(), 32);
}

#[test]
fn generate_nonce_is_32_alphanumeric() {
    let nonce = generate_nonce();
    assert_eq!(nonce.len(), 32);
    assert!(nonce.chars().all(|c| c.is_ascii_alphanumeric()));
    assert_ne!(nonce, generate_nonce());
    assert_eq!(generate_nonce_with_length(16).len(), 16);
}

#[test]
fn timestamp_is_unix_seconds() {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    assert!((get_timestamp() - now).abs() <= 1);
}

#[test]
fn uuid_validation() {
    assert!(is_valid_uuid(APP_ID));
    assert!(is_valid_uuid(&APP_ID.to_uppercase()));
    assert!(is_valid_uuid(AUTHORIZATION_ID));
    assert!(!is_valid_uuid("not-a-uuid"));
    assert!(!is_valid_uuid(""));
    // Version nibble must be 1-5, variant nibble 8/9/a/b.
    assert!(!is_valid_uuid("00000000-0000-6000-8000-000000000000"));
    assert!(!is_valid_uuid("00000000-0000-4000-c000-000000000000"));
}

#[test]
fn basic_signature_golden_value() {
    let signature = calculate_basic_signature(
        APP_ID,
        APP_SECRET,
        TIMESTAMP,
        NONCE,
        &json!({ "key": "value" }),
    );
    assert_eq!(signature, "ef2f001fc1afbd56b4008bef79bda694");
}

#[test]
fn resource_signature_golden_value() {
    let signature = calculate_resource_signature(
        APP_ID,
        APP_SECRET,
        AUTHORIZATION_ID,
        TIMESTAMP,
        NONCE,
        &json!({ "key": "value" }),
    );
    assert_eq!(signature, "68002763ce9a8b5ca6f5a2d9199056d6");
    assert_ne!(
        signature,
        calculate_basic_signature(
            APP_ID,
            APP_SECRET,
            TIMESTAMP,
            NONCE,
            &json!({ "key": "value" })
        )
    );
}

#[test]
fn signature_sorts_top_level_keys() {
    let a = calculate_basic_signature(
        APP_ID,
        APP_SECRET,
        TIMESTAMP,
        NONCE,
        &json!({ "a": 1, "b": 2 }),
    );
    let b = calculate_basic_signature(
        APP_ID,
        APP_SECRET,
        TIMESTAMP,
        NONCE,
        &json!({ "b": 2, "a": 1 }),
    );
    assert_eq!(a, b);
}

#[test]
fn signature_sorts_keys_inside_objects_nested_in_arrays() {
    let a = calculate_basic_signature(
        APP_ID,
        APP_SECRET,
        TIMESTAMP,
        NONCE,
        &json!({
            "coinIds": [{ "coinId": "CLCC", "network": "ethereum-sepolia" }],
            "primaryManager": [{ "unitId": 1, "coinId": "CLCC" }]
        }),
    );
    let b = calculate_basic_signature(
        APP_ID,
        APP_SECRET,
        TIMESTAMP,
        NONCE,
        &json!({
            "primaryManager": [{ "coinId": "CLCC", "unitId": 1 }],
            "coinIds": [{ "network": "ethereum-sepolia", "coinId": "CLCC" }]
        }),
    );
    assert_eq!(a, b);
}

#[test]
fn signature_preserves_array_element_order() {
    let a = calculate_basic_signature(
        APP_ID,
        APP_SECRET,
        TIMESTAMP,
        NONCE,
        &json!({ "items": [{ "i": 1 }, { "i": 2 }] }),
    );
    let b = calculate_basic_signature(
        APP_ID,
        APP_SECRET,
        TIMESTAMP,
        NONCE,
        &json!({ "items": [{ "i": 2 }, { "i": 1 }] }),
    );
    assert_ne!(a, b);
}

#[test]
fn sort_keys_drops_null_object_values_and_maps_null_array_items_to_objects() {
    let sorted = sort_keys(&json!({
        "a": null,
        "b": 1,
        "nested": { "x": null, "y": 2 },
        "list": [null, { "z": null, "k": 1 }]
    }));
    assert_eq!(
        sorted,
        json!({
            "b": 1,
            "nested": { "y": 2 },
            "list": [{}, { "k": 1 }]
        })
    );
    // Top-level null behaves like an empty object.
    assert_eq!(sort_keys(&Value::Null), json!({}));
    assert_eq!(serialize_with_sorted_keys(&Value::Null), "{}");
}

#[test]
fn sort_keys_uses_javascript_utf16_key_order_and_preserves_order_in_output() {
    // JS Array.prototype.sort compares UTF-16 code units:
    // 'a' (0x61) < U+1F600 surrogate 0xD83D < U+FF01 (0xFF01).
    // (UTF-8 byte order would wrongly put U+FF01 before U+1F600.)
    let sorted = sort_keys(&json!({
        "\u{1F600}": 2,
        "\u{FF01}": 1,
        "a": 3
    }));
    let keys: Vec<&str> = sorted
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, vec!["a", "\u{1F600}", "\u{FF01}"]);
    assert_eq!(
        serialize_with_sorted_keys(&json!({
            "\u{1F600}": 2,
            "\u{FF01}": 1,
            "a": 3
        })),
        "{\"a\":3,\"\u{1F600}\":2,\"\u{FF01}\":1}"
    );
}

#[test]
fn sort_keys_normalizes_integral_floats_like_json_stringify() {
    assert_eq!(
        serialize_with_sorted_keys(&json!({ "x": 100.0, "y": 1.5 })),
        "{\"x\":100,\"y\":1.5}"
    );
}

#[test]
fn unicode_values_affect_signature() {
    let a = calculate_basic_signature(
        APP_ID,
        APP_SECRET,
        TIMESTAMP,
        NONCE,
        &json!({ "memo": "你好世界" }),
    );
    let b = calculate_basic_signature(
        APP_ID,
        APP_SECRET,
        TIMESTAMP,
        NONCE,
        &json!({ "memo": "你好，世界" }),
    );
    assert_eq!(a.len(), 32);
    assert_ne!(a, b);
}

#[test]
fn build_basic_info_and_with_authorization() {
    let info = build_basic_info(
        APP_ID,
        APP_SECRET,
        TIMESTAMP,
        NONCE,
        &json!({ "key": "value" }),
    );
    assert_eq!(info.app_id, APP_ID);
    assert_eq!(info.timestamp, TIMESTAMP);
    assert_eq!(info.nonce, NONCE);
    assert_eq!(info.signature, "ef2f001fc1afbd56b4008bef79bda694");

    let resource = build_basic_info_with_authorization(
        APP_ID,
        APP_SECRET,
        AUTHORIZATION_ID,
        TIMESTAMP,
        NONCE,
        &json!({ "key": "value" }),
    );
    assert_eq!(resource.authorization_id, AUTHORIZATION_ID);
    assert_eq!(resource.signature, "68002763ce9a8b5ca6f5a2d9199056d6");

    let serialized = serde_json::to_value(&resource).unwrap();
    assert_eq!(serialized["appId"], APP_ID);
    assert_eq!(serialized["authorizationId"], AUTHORIZATION_ID);
    assert_eq!(serialized["timestamp"], TIMESTAMP);
}

#[test]
fn timestamp_validation() {
    let now = get_timestamp();
    assert!(is_timestamp_valid(now, 300));
    assert!(is_timestamp_valid(now - 300, 300));
    assert!(!is_timestamp_valid(now - 301, 300));
}

#[test]
fn signature_type_names() {
    assert_eq!(SignatureType::Basic.as_str(), "basic");
    assert_eq!(SignatureType::Resource.as_str(), "resource");
}
