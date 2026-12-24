use openplatform_sdk::{
    custody_error_info, custody_errors_for_route, get_custody_error_info, is_custody_error,
    is_retryable_error, CustodyErrorCategory, Error, ErrorCode, SdkError, CUSTODY_ERRORS,
};

fn api_error(code: i64, message: &str, status: u16) -> SdkError {
    SdkError::from_api_response(code, message, status, Some("trace-1"))
}

#[test]
fn gateway_code_mappings() {
    let err = api_error(40001, "x", 400);
    assert_eq!(err.code, ErrorCode::ValidationMissingRequired);
    assert_eq!(err.message, "Missing required parameter: x");
    assert_eq!(err.http_status, Some(400));
    assert_eq!(err.api_code, Some(40001));
    assert_eq!(err.trace_id.as_deref(), Some("trace-1"));
    assert!(!err.is_retryable);

    assert_eq!(
        api_error(40002, "x", 400).code,
        ErrorCode::ValidationInvalidFormat
    );
    for code in 40101..=40107 {
        let err = api_error(code, "x", 401);
        assert_eq!(err.code, ErrorCode::ApiUnauthorized);
        assert!(err.message.starts_with("Authentication failed: "));
    }
    let err = api_error(40301, "x", 403);
    assert_eq!(err.code, ErrorCode::ApiForbidden);
    assert_eq!(err.message, "Access denied: x");

    assert_eq!(api_error(40401, "x", 404).code, ErrorCode::ApiNotFound);
    assert_eq!(api_error(40901, "x", 409).code, ErrorCode::ApiConflict);
    assert_eq!(api_error(40902, "x", 409).code, ErrorCode::ApiConflict);
    assert_eq!(api_error(42901, "x", 429).code, ErrorCode::ApiRateLimited);
    assert_eq!(api_error(50001, "x", 500).code, ErrorCode::ApiServerError);
    assert_eq!(api_error(50301, "x", 503).code, ErrorCode::ApiServerError);
    assert_eq!(api_error(500, "x", 500).code, ErrorCode::ApiServerError);

    let unknown = api_error(45000, "custom", 400);
    assert_eq!(unknown.code, ErrorCode::ApiError);
    assert!(unknown.message.contains("[45000]"));
    assert_eq!(unknown.api_code, Some(45000));
}

#[test]
fn custody_business_codes() {
    let err = api_error(400030, "BOARD_NOT_EXIST", 200);
    assert_eq!(err.code, ErrorCode::CustodyStateError);
    assert_eq!(err.api_code, Some(400030));
    assert_eq!(err.constant(), Some("BOARD_NOT_EXIST"));
    assert_eq!(err.category, Some(CustodyErrorCategory::State));
    assert!(err.message.contains("BOARD_NOT_EXIST"));
    assert!(!err.is_retryable);
    assert!(err.is_custody_error());

    let err = api_error(400006, "ACCOUNT_NOT_EXIST", 200);
    assert_eq!(err.code, ErrorCode::CustodyStateError);
    assert!(err.message.contains("does not belong to this company"));
    assert!(get_custody_error_info(400006)
        .unwrap()
        .meaning_zh
        .contains("账户不存在"));

    assert_eq!(
        api_error(400103, "THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS", 200).code,
        ErrorCode::CustodyResourceNotExists
    );
    for code in [300004, 400440] {
        assert_eq!(
            api_error(code, "X", 200).code,
            ErrorCode::CustodyInsufficientFunds
        );
    }
    assert_eq!(
        api_error(400216, "NETWORK_NOT_SUPPORT", 200).code,
        ErrorCode::CustodyValidationError
    );
    assert_eq!(
        api_error(120042, "ONLY_ACQUIRING_ACCOUNT_ALLOWED", 200).code,
        ErrorCode::CustodyValidationError
    );

    let err = api_error(400441, "ADDRESS_BALANCE_CHECK_FAILED", 200);
    assert_eq!(err.category, Some(CustodyErrorCategory::Infra));
    assert!(err.is_retryable);
}

#[test]
fn custom_message_is_preserved_for_custody_errors() {
    let err = api_error(400030, "whatever the server said", 200);
    assert!(err
        .message
        .starts_with("Custody error [400030] BOARD_NOT_EXIST: "));
    assert!(err.message.contains("whatever the server said"));
}

#[test]
fn gateway_500_is_retryable() {
    let err = api_error(500, "Request failed with status code 502", 500);
    assert_eq!(err.code, ErrorCode::ApiServerError);
    assert_eq!(err.api_constant, None);
    assert!(err.is_retryable);
}

#[test]
fn sdk_error_constructors_and_helpers() {
    let err = SdkError::new(ErrorCode::ApiError, "boom").with_http_status(500);
    assert_eq!(err.code, ErrorCode::ApiError);
    assert_eq!(err.message, "boom");
    assert_eq!(err.http_status, Some(500));
    assert!(err.is_retryable);

    let err = SdkError::new(ErrorCode::ApiError, "bad").with_http_status(400);
    assert!(!err.is_retryable);

    let err = SdkError::new(ErrorCode::HttpTimeout, "timeout");
    assert!(err.is_retryable);

    let err = Error::api(api_error(400030, "x", 200));
    assert!(is_custody_error(&err));
    assert!(!is_retryable_error(&err));
    assert_eq!(err.api_code(), Some(400030));
    assert_eq!(err.trace_id(), Some("trace-1"));
    assert_eq!(err.http_status(), Some(200));
    assert_eq!(err.constant(), Some("BOARD_NOT_EXIST"));
    assert_eq!(err.category(), Some(CustodyErrorCategory::State));
    assert_eq!(err.code(), ErrorCode::CustodyStateError);

    let err = Error::api(api_error(400441, "x", 200));
    assert!(is_retryable_error(&err));

    let err = Error::api(api_error(40102, "x", 401));
    assert!(!is_custody_error(&err));
    assert_eq!(err.api_code(), Some(40102));

    let err = Error::decode("bad json");
    assert_eq!(err.code(), ErrorCode::ApiError);
    assert!(!err.is_retryable());
    assert_eq!(err.message(), "bad json");

    let err = Error::config(SdkError::new(
        ErrorCode::ConfigMissingBaseUrl,
        "baseUrl is required",
    ));
    assert_eq!(err.code(), ErrorCode::ConfigMissingBaseUrl);
}

#[test]
fn error_conversions() {
    let sdk = SdkError::new(ErrorCode::HttpTimeout, "timeout");
    let err: Error = sdk.clone().into();
    assert!(matches!(err, Error::Api(_)));
    assert_eq!(err.code(), ErrorCode::HttpTimeout);
    let back: SdkError = err.into();
    assert_eq!(back, sdk);
}

#[test]
fn error_code_names_and_messages() {
    let codes = [
        ErrorCode::ConfigMissingBaseUrl,
        ErrorCode::ConfigMissingAppId,
        ErrorCode::ConfigMissingAppSecret,
        ErrorCode::ConfigInvalidAppId,
        ErrorCode::TokenNotFound,
        ErrorCode::TokenExpired,
        ErrorCode::TokenRefreshFailed,
        ErrorCode::SignatureInvalid,
        ErrorCode::SignatureTimestampInvalid,
        ErrorCode::SignatureNonceMissing,
        ErrorCode::HttpRequestFailed,
        ErrorCode::HttpTimeout,
        ErrorCode::HttpNetworkError,
        ErrorCode::ApiError,
        ErrorCode::ApiUnauthorized,
        ErrorCode::ApiForbidden,
        ErrorCode::ApiNotFound,
        ErrorCode::ApiConflict,
        ErrorCode::ApiRateLimited,
        ErrorCode::ApiServerError,
        ErrorCode::ValidationError,
        ErrorCode::ValidationMissingRequired,
        ErrorCode::ValidationInvalidFormat,
        ErrorCode::CustodyValidationError,
        ErrorCode::CustodyStateError,
        ErrorCode::CustodyResourceNotExists,
        ErrorCode::CustodyInsufficientFunds,
        ErrorCode::CustodyBusinessError,
    ];
    for code in codes {
        assert!(!code.as_str().is_empty());
        assert!(!code.default_message().is_empty());
        assert_eq!(code.to_string(), code.as_str());
    }
    assert_eq!(ErrorCode::ApiError.as_str(), "API_ERROR");
    assert_eq!(ErrorCode::CustodyStateError.as_str(), "CUSTODY_STATE_ERROR");
    assert_eq!(
        ErrorCode::CustodyStateError.default_message(),
        "Custody rejected the request because of the current state (missing/duplicate/pending)"
    );
}

#[test]
fn custody_registry_stays_consistent() {
    assert_eq!(CUSTODY_ERRORS.len(), 35);
    for info in CUSTODY_ERRORS {
        let looked_up = custody_error_info(info.code).expect("registered code");
        assert_eq!(looked_up.constant, info.constant);
        assert!(!info.meaning.is_empty());
        assert!(!info.meaning_zh.is_empty());
    }
    assert_eq!(
        custody_error_info(400030).unwrap().constant,
        "BOARD_NOT_EXIST"
    );
    assert!(custody_error_info(999999).is_none());

    let payout_route = custody_errors_for_route("treasury-payout").unwrap();
    assert!(payout_route.contains(&400440));
    let init_route = custody_errors_for_route("board-init").unwrap();
    assert!(init_route.contains(&400070));
    assert!(custody_errors_for_route("unknown-route").is_none());
}

#[test]
fn category_names() {
    assert_eq!(CustodyErrorCategory::Validation.as_str(), "VALIDATION");
    assert_eq!(CustodyErrorCategory::Auth.as_str(), "AUTH");
    assert_eq!(CustodyErrorCategory::State.as_str(), "STATE");
    assert_eq!(CustodyErrorCategory::Capacity.as_str(), "CAPACITY");
    assert_eq!(CustodyErrorCategory::Infra.as_str(), "INFRA");
}
