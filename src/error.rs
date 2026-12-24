//! SDK error model.
//!
//! Mirrors the Node.js SDK `error.ts`: a single [`SdkError`] carries an
//! [`ErrorCode`], the raw business `api_code` from the gateway, `trace_id`,
//! HTTP status and custody error metadata, wrapped in an [`Error`] so callers
//! can distinguish API failures (`Error::Api`) from transport/configuration
//! problems.

use std::fmt;

use crate::custody_errors::{custody_error_info, CustodyErrorCategory, CustodyErrorInfo};

/// SDK error codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    // Configuration errors
    ConfigMissingBaseUrl,
    ConfigMissingAppId,
    ConfigMissingAppSecret,
    ConfigInvalidAppId,

    // Token errors
    TokenNotFound,
    TokenExpired,
    TokenRefreshFailed,

    // Signature errors
    SignatureInvalid,
    SignatureTimestampInvalid,
    SignatureNonceMissing,

    // HTTP errors
    HttpRequestFailed,
    HttpTimeout,
    HttpNetworkError,

    // API errors
    ApiError,
    ApiUnauthorized,
    ApiForbidden,
    ApiNotFound,
    ApiConflict,
    ApiRateLimited,
    ApiServerError,

    // Validation errors
    ValidationError,
    ValidationMissingRequired,
    ValidationInvalidFormat,

    // Custody business errors (4xxxx / 300004 / 120042 after the gateway)
    CustodyValidationError,
    CustodyStateError,
    CustodyResourceNotExists,
    CustodyInsufficientFunds,
    CustodyBusinessError,
}

impl ErrorCode {
    /// Uppercase constant name, matching the Node.js `SDKErrorCode` values.
    pub fn as_str(&self) -> &'static str {
        match self {
            ErrorCode::ConfigMissingBaseUrl => "CONFIG_MISSING_BASE_URL",
            ErrorCode::ConfigMissingAppId => "CONFIG_MISSING_APP_ID",
            ErrorCode::ConfigMissingAppSecret => "CONFIG_MISSING_APP_SECRET",
            ErrorCode::ConfigInvalidAppId => "CONFIG_INVALID_APP_ID",
            ErrorCode::TokenNotFound => "TOKEN_NOT_FOUND",
            ErrorCode::TokenExpired => "TOKEN_EXPIRED",
            ErrorCode::TokenRefreshFailed => "TOKEN_REFRESH_FAILED",
            ErrorCode::SignatureInvalid => "SIGNATURE_INVALID",
            ErrorCode::SignatureTimestampInvalid => "SIGNATURE_TIMESTAMP_INVALID",
            ErrorCode::SignatureNonceMissing => "SIGNATURE_NONCE_MISSING",
            ErrorCode::HttpRequestFailed => "HTTP_REQUEST_FAILED",
            ErrorCode::HttpTimeout => "HTTP_TIMEOUT",
            ErrorCode::HttpNetworkError => "HTTP_NETWORK_ERROR",
            ErrorCode::ApiError => "API_ERROR",
            ErrorCode::ApiUnauthorized => "API_UNAUTHORIZED",
            ErrorCode::ApiForbidden => "API_FORBIDDEN",
            ErrorCode::ApiNotFound => "API_NOT_FOUND",
            ErrorCode::ApiConflict => "API_CONFLICT",
            ErrorCode::ApiRateLimited => "API_RATE_LIMITED",
            ErrorCode::ApiServerError => "API_SERVER_ERROR",
            ErrorCode::ValidationError => "VALIDATION_ERROR",
            ErrorCode::ValidationMissingRequired => "VALIDATION_MISSING_REQUIRED",
            ErrorCode::ValidationInvalidFormat => "VALIDATION_INVALID_FORMAT",
            ErrorCode::CustodyValidationError => "CUSTODY_VALIDATION_ERROR",
            ErrorCode::CustodyStateError => "CUSTODY_STATE_ERROR",
            ErrorCode::CustodyResourceNotExists => "CUSTODY_RESOURCE_NOT_EXISTS",
            ErrorCode::CustodyInsufficientFunds => "CUSTODY_INSUFFICIENT_FUNDS",
            ErrorCode::CustodyBusinessError => "CUSTODY_BUSINESS_ERROR",
        }
    }

    /// Default human-readable message (mirrors `ErrorCodeMessages` in Node).
    pub fn default_message(&self) -> &'static str {
        match self {
            ErrorCode::ConfigMissingBaseUrl => {
                "Configuration missing: baseUrl is required"
            }
            ErrorCode::ConfigMissingAppId => "Configuration missing: appId is required",
            ErrorCode::ConfigMissingAppSecret => {
                "Configuration missing: appSecret is required"
            }
            ErrorCode::ConfigInvalidAppId => {
                "Configuration invalid: appId must be a valid UUID"
            }
            ErrorCode::TokenNotFound => "Token not found in response",
            ErrorCode::TokenExpired => "Access token has expired",
            ErrorCode::TokenRefreshFailed => "Failed to refresh access token",
            ErrorCode::SignatureInvalid => "Invalid request signature",
            ErrorCode::SignatureTimestampInvalid => {
                "Request timestamp is invalid or expired"
            }
            ErrorCode::SignatureNonceMissing => "Request nonce is missing",
            ErrorCode::HttpRequestFailed => "HTTP request failed",
            ErrorCode::HttpTimeout => "Request timed out",
            ErrorCode::HttpNetworkError => "Network connection error",
            ErrorCode::ApiError => "API request failed",
            ErrorCode::ApiUnauthorized => "Authentication failed",
            ErrorCode::ApiForbidden => "Access forbidden",
            ErrorCode::ApiNotFound => "Resource not found",
            ErrorCode::ApiConflict => "Resource conflict",
            ErrorCode::ApiRateLimited => "Rate limit exceeded",
            ErrorCode::ApiServerError => "Server error",
            ErrorCode::ValidationError => "Validation error",
            ErrorCode::ValidationMissingRequired => "Missing required field",
            ErrorCode::ValidationInvalidFormat => "Invalid field format",
            ErrorCode::CustodyValidationError => {
                "Custody rejected the request (invalid parameters or business rule)"
            }
            ErrorCode::CustodyStateError => {
                "Custody rejected the request because of the current state (missing/duplicate/pending)"
            }
            ErrorCode::CustodyResourceNotExists => {
                "resourceKey does not exist or is not active in custody (400103)"
            }
            ErrorCode::CustodyInsufficientFunds => {
                "Insufficient balance or poolable amount in custody"
            }
            ErrorCode::CustodyBusinessError => {
                "Other custody business error (see apiCode/apiConstant)"
            }
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// SDK error details shared by every [`Error`] variant.
#[derive(Debug, Clone, PartialEq)]
pub struct SdkError {
    /// SDK error code (mapped from the raw API code when applicable).
    pub code: ErrorCode,
    /// Human-readable message.
    pub message: String,
    /// HTTP status code when the error came from an HTTP response (or `408` for
    /// timeouts, `0` for network errors).
    pub http_status: Option<u16>,
    /// Raw business code from the gateway/custody response (`None` for local errors).
    pub api_code: Option<i64>,
    /// Symbolic custody constant (e.g. `BOARD_NOT_EXIST`) when the API responded with one.
    pub api_constant: Option<&'static str>,
    /// English custody meaning.
    pub api_meaning: Option<&'static str>,
    /// Chinese custody meaning.
    pub api_meaning_zh: Option<&'static str>,
    /// Custody error category when known.
    pub category: Option<CustodyErrorCategory>,
    /// Gateway trace id, when returned.
    pub trace_id: Option<String>,
    /// Whether the error is worth retrying.
    pub is_retryable: bool,
}

impl SdkError {
    /// Create a local SDK error (transport / config / signature / decode errors).
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        let message = message.into();
        let is_retryable = determine_retryable(code, None);
        Self {
            code,
            message,
            http_status: None,
            api_code: None,
            api_constant: None,
            api_meaning: None,
            api_meaning_zh: None,
            category: None,
            trace_id: None,
            is_retryable,
        }
    }

    /// Attach an HTTP status code and recompute retryability.
    pub fn with_http_status(mut self, http_status: u16) -> Self {
        self.http_status = Some(http_status);
        self.is_retryable = determine_retryable(self.code, Some(http_status));
        self
    }

    /// Create a configuration error.
    pub fn config(code: ErrorCode, message: impl Into<String>) -> Self {
        Self::new(code, message)
    }

    /// Create an error from a non-success gateway/custody response envelope.
    pub fn from_api_response(
        code: i64,
        message: &str,
        http_status: u16,
        trace_id: Option<&str>,
    ) -> Self {
        let mapped = map_api_error(code, message);
        let info = custody_error_info(code);
        let is_retryable = match info {
            Some(info) => info.retryable,
            None => determine_retryable(mapped.code, Some(http_status)),
        };
        Self {
            code: mapped.code,
            message: mapped.message,
            http_status: Some(http_status),
            api_code: Some(code),
            api_constant: info.map(|info| info.constant),
            api_meaning: info.map(|info| info.meaning),
            api_meaning_zh: info.map(|info| info.meaning_zh),
            category: info.map(|info| info.category),
            trace_id: trace_id.map(str::to_string),
            is_retryable,
        }
    }

    /// The symbolic custody constant (e.g. `BOARD_NOT_EXIST`) when present.
    pub fn constant(&self) -> Option<&'static str> {
        self.api_constant
    }

    /// Alias for [`SdkError::is_retryable`].
    pub fn retryable(&self) -> bool {
        self.is_retryable
    }

    /// True when the error carries a custody business code (`4xxxx`, `300004`, `120042`).
    pub fn is_custody_error(&self) -> bool {
        matches!(self.api_code, Some(code) if custody_error_info(code).is_some())
    }
}

impl fmt::Display for SdkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SdkError {}

/// Top-level SDK error.
///
/// API business failures are surfaced as [`Error::Api`]; local/transport
/// failures use the other variants. Every variant wraps an [`SdkError`] with
/// the same fields, so [`Error::code`], [`Error::api_code`] and friends work
/// uniformly.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// The API returned a non-success `code` in its response envelope (or an
    /// HTTP error response carrying a `{ code, message }` envelope).
    Api(SdkError),
    /// Transport-level failure: HTTP error without envelope, timeout, network error.
    Http(SdkError),
    /// Invalid SDK configuration.
    Config(SdkError),
    /// Signature / callback verification failure.
    Signature(SdkError),
    /// Response could not be parsed or deserialized, or request could not be serialized.
    Decode(SdkError),
}

impl Error {
    /// Convenience constructor for [`Error::Api`].
    pub fn api(error: SdkError) -> Self {
        Error::Api(error)
    }

    /// Convenience constructor for [`Error::Http`].
    pub fn http(error: SdkError) -> Self {
        Error::Http(error)
    }

    /// Convenience constructor for [`Error::Config`].
    pub fn config(error: SdkError) -> Self {
        Error::Config(error)
    }

    /// Convenience constructor for [`Error::Signature`].
    pub fn signature(error: SdkError) -> Self {
        Error::Signature(error)
    }

    /// Convenience constructor for [`Error::Decode`].
    pub fn decode(message: impl Into<String>) -> Self {
        Error::Decode(SdkError::new(ErrorCode::ApiError, message))
    }

    /// Borrow the inner [`SdkError`].
    pub fn sdk_error(&self) -> &SdkError {
        match self {
            Error::Api(e)
            | Error::Http(e)
            | Error::Config(e)
            | Error::Signature(e)
            | Error::Decode(e) => e,
        }
    }

    /// Consume the error and return the inner [`SdkError`].
    pub fn into_sdk_error(self) -> SdkError {
        match self {
            Error::Api(e)
            | Error::Http(e)
            | Error::Config(e)
            | Error::Signature(e)
            | Error::Decode(e) => e,
        }
    }

    /// SDK error code.
    pub fn code(&self) -> ErrorCode {
        self.sdk_error().code
    }

    /// Human-readable error message.
    pub fn message(&self) -> &str {
        &self.sdk_error().message
    }

    /// Raw business code from the gateway/custody response, if any.
    pub fn api_code(&self) -> Option<i64> {
        self.sdk_error().api_code
    }

    /// Gateway trace id, if any.
    pub fn trace_id(&self) -> Option<&str> {
        self.sdk_error().trace_id.as_deref()
    }

    /// HTTP status code, if any.
    pub fn http_status(&self) -> Option<u16> {
        self.sdk_error().http_status
    }

    /// Symbolic custody constant, if any.
    pub fn constant(&self) -> Option<&'static str> {
        self.sdk_error().api_constant
    }

    /// Custody error category, if any.
    pub fn category(&self) -> Option<CustodyErrorCategory> {
        self.sdk_error().category
    }

    /// Whether the error is safe to retry.
    pub fn is_retryable(&self) -> bool {
        self.sdk_error().is_retryable
    }

    /// True when the error carries a custody business code.
    pub fn is_custody_error(&self) -> bool {
        self.sdk_error().is_custody_error()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.sdk_error().message)
    }
}

impl std::error::Error for Error {}

impl From<SdkError> for Error {
    fn from(error: SdkError) -> Self {
        Error::Api(error)
    }
}

impl From<Error> for SdkError {
    fn from(error: Error) -> Self {
        error.into_sdk_error()
    }
}

/// True when the error carries a custody business code (`4xxxx`, `300004`, `120042`).
pub fn is_custody_error(error: &Error) -> bool {
    error.is_custody_error()
}

/// True when the error is safe to retry from a transport standpoint.
pub fn is_retryable_error(error: &Error) -> bool {
    error.is_retryable()
}

/// Registry entry for a custody error code, or `None`.
pub fn get_custody_error_info(code: i64) -> Option<&'static CustodyErrorInfo> {
    custody_error_info(code)
}

struct MappedError {
    code: ErrorCode,
    message: String,
}

/// Map a gateway/custody business code to an SDK error code + human message.
///
/// Gateway codes (4xxxx / 5xxxx) keep their original semantics; custody
/// business codes map to category-specific SDK codes so callers can branch on
/// `error.code` without hard-coding numbers. `error.api_code` /
/// `error.api_constant` keep the exact code and symbol name for precise handling.
fn map_api_error(code: i64, message: &str) -> MappedError {
    // ---- gateway codes (openplatform-api-service) ----
    match code {
        40001 => {
            return MappedError {
                code: ErrorCode::ValidationMissingRequired,
                message: format!("Missing required parameter: {message}"),
            }
        }
        40002 => {
            return MappedError {
                code: ErrorCode::ValidationInvalidFormat,
                message: format!("Invalid parameter format: {message}"),
            }
        }
        40101..=40107 => {
            return MappedError {
                code: ErrorCode::ApiUnauthorized,
                message: format!("Authentication failed: {message}"),
            }
        }
        40301 => {
            return MappedError {
                code: ErrorCode::ApiForbidden,
                message: format!("Access denied: {message}"),
            }
        }
        40401 => {
            return MappedError {
                code: ErrorCode::ApiNotFound,
                message: format!("Resource not found: {message}"),
            }
        }
        40901 | 40902 => {
            return MappedError {
                code: ErrorCode::ApiConflict,
                message: format!("Conflict: {message}"),
            }
        }
        42901 => {
            return MappedError {
                code: ErrorCode::ApiRateLimited,
                message: format!("Rate limit exceeded: {message}"),
            }
        }
        500 => {
            return MappedError {
                code: ErrorCode::ApiServerError,
                message: format!("Upstream failure (gateway dropped custody body): {message}"),
            }
        }
        50001 => {
            return MappedError {
                code: ErrorCode::ApiServerError,
                message: format!("Server error: {message}"),
            }
        }
        50301 => {
            return MappedError {
                code: ErrorCode::ApiServerError,
                message: format!("Service unavailable: {message}"),
            }
        }
        _ => {}
    }

    // ---- custody business codes (docs/third-party-api-error-codes.md) ----
    if let Some(info) = custody_error_info(code) {
        let prefix = format!("Custody error [{code}] {}", info.constant);
        let text = if !message.is_empty() && message != info.constant {
            format!("{prefix}: {message}")
        } else {
            format!("{prefix}: {}", info.meaning)
        };
        let mapped_code = match code {
            400103 => ErrorCode::CustodyResourceNotExists,
            300004 | 400440 => ErrorCode::CustodyInsufficientFunds,
            _ => match info.category {
                CustodyErrorCategory::Validation => ErrorCode::CustodyValidationError,
                CustodyErrorCategory::State => ErrorCode::CustodyStateError,
                _ => ErrorCode::CustodyBusinessError,
            },
        };
        return MappedError {
            code: mapped_code,
            message: text,
        };
    }

    if (40000..50000).contains(&code) {
        return MappedError {
            code: ErrorCode::ApiError,
            message: format!("API error [{code}]: {message}"),
        };
    }
    MappedError {
        code: ErrorCode::ApiError,
        message: message.to_string(),
    }
}

/// Retryability heuristic: transport timeouts/network errors, rate limits and
/// 5xx server errors are retryable. Custody business errors use the registry's
/// `retryable` flag instead (handled by [`SdkError::from_api_response`]).
fn determine_retryable(code: ErrorCode, http_status: Option<u16>) -> bool {
    if matches!(
        code,
        ErrorCode::HttpTimeout
            | ErrorCode::HttpNetworkError
            | ErrorCode::ApiRateLimited
            | ErrorCode::ApiServerError
    ) {
        return true;
    }
    if let Some(status) = http_status {
        if status >= 500 || status == 0 {
            return true;
        }
    }
    false
}
