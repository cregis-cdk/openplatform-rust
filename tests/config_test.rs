use std::time::Duration;

use openplatform_sdk::{
    CregisCdkClient, Error, ErrorCode, SdkConfig, DEFAULT_CALLBACK_TIMESTAMP_TOLERANCE_MS,
    DEFAULT_TIMEOUT,
};

const APP_ID: &str = "00000000-0000-4000-8000-000000000000";
const APP_SECRET: &str = "test-app-secret";

fn valid_builder() -> openplatform_sdk::SdkConfigBuilder {
    SdkConfig::builder()
        .base_url("http://127.0.0.1:1000")
        .app_id(APP_ID)
        .app_secret(APP_SECRET)
}

#[test]
fn builder_defaults() {
    let config = valid_builder().build().unwrap();
    assert_eq!(config.base_url, "http://127.0.0.1:1000");
    assert_eq!(config.app_id, APP_ID);
    assert_eq!(config.app_secret, APP_SECRET);
    assert_eq!(config.timeout, DEFAULT_TIMEOUT);
    assert_eq!(config.timeout, Duration::from_secs(30));
    assert!(!config.debug);
    assert_eq!(
        config.callback_timestamp_tolerance_ms,
        DEFAULT_CALLBACK_TIMESTAMP_TOLERANCE_MS
    );
    assert_eq!(config.callback_timestamp_tolerance_ms, 300_000);
}

#[test]
fn builder_options() {
    let config = valid_builder()
        .timeout_ms(5_000)
        .debug(true)
        .callback_timestamp_tolerance_ms(60_000)
        .build()
        .unwrap();
    assert_eq!(config.timeout, Duration::from_millis(5_000));
    assert!(config.debug);
    assert_eq!(config.callback_timestamp_tolerance_ms, 60_000);

    let config = valid_builder()
        .timeout(Duration::from_secs(10))
        .build()
        .unwrap();
    assert_eq!(config.timeout, Duration::from_secs(10));
}

#[test]
fn missing_base_url_is_rejected() {
    let err = SdkConfig::builder()
        .app_id(APP_ID)
        .app_secret(APP_SECRET)
        .build()
        .unwrap_err();
    assert!(matches!(err, Error::Config(_)));
    assert_eq!(err.code(), ErrorCode::ConfigMissingBaseUrl);
    assert_eq!(err.message(), "baseUrl is required");
}

#[test]
fn missing_app_id_is_rejected() {
    let err = SdkConfig::builder()
        .base_url("http://127.0.0.1:1000")
        .app_secret(APP_SECRET)
        .build()
        .unwrap_err();
    assert_eq!(err.code(), ErrorCode::ConfigMissingAppId);
    assert_eq!(err.message(), "appId is required");
}

#[test]
fn invalid_app_id_is_rejected() {
    let err = SdkConfig::builder()
        .base_url("http://127.0.0.1:1000")
        .app_id("not-a-uuid")
        .app_secret(APP_SECRET)
        .build()
        .unwrap_err();
    assert_eq!(err.code(), ErrorCode::ConfigInvalidAppId);
    assert_eq!(err.message(), "appId must be a valid UUID");
}

#[test]
fn missing_app_secret_is_rejected() {
    let err = SdkConfig::builder()
        .base_url("http://127.0.0.1:1000")
        .app_id(APP_ID)
        .build()
        .unwrap_err();
    assert_eq!(err.code(), ErrorCode::ConfigMissingAppSecret);
    assert_eq!(err.message(), "appSecret is required");
}

#[test]
fn validate_is_called_by_new() {
    let config = SdkConfig::new("http://127.0.0.1:1000", APP_ID, APP_SECRET);
    assert!(config.validate().is_ok());
    let client = CregisCdkClient::new(config).unwrap();
    assert_eq!(client.config().app_id, APP_ID);

    let invalid = SdkConfig::new("", APP_ID, APP_SECRET);
    let err = CregisCdkClient::new(invalid).unwrap_err();
    assert_eq!(err.code(), ErrorCode::ConfigMissingBaseUrl);
    assert!(matches!(err, Error::Config(_)));
}

#[test]
fn debug_output_masks_app_secret() {
    let config = valid_builder().build().unwrap();
    let debug = format!("{config:?}");
    assert!(debug.contains(APP_ID));
    assert!(!debug.contains(APP_SECRET));
    assert!(debug.contains("***"));

    let client = CregisCdkClient::new(config).unwrap();
    let debug = format!("{client:?}");
    assert!(!debug.contains(APP_SECRET));
}
