//! HTTP transport for the SDK.
//!
//! Wraps a blocking `reqwest` client (rustls TLS, no native OpenSSL) and
//! implements the gateway response-envelope handling and error mapping from
//! the Node.js SDK `http.ts`.

use reqwest::blocking::Client;
use reqwest::header::{CONTENT_TYPE, USER_AGENT};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::config::SdkConfig;
use crate::error::{Error, ErrorCode, SdkError};
use crate::version::{user_agent, SDK_LANGUAGE, SDK_NAME, SDK_VERSION};

pub(crate) struct HttpClient {
    client: Client,
    base_url: String,
    debug: bool,
}

impl HttpClient {
    pub(crate) fn new(config: &SdkConfig) -> Result<Self, Error> {
        let mut builder = Client::builder();
        if !config.timeout.is_zero() {
            builder = builder.timeout(config.timeout);
        }
        let client = builder.build().map_err(|err| {
            Error::http(SdkError::new(
                ErrorCode::HttpRequestFailed,
                format!("Failed to build HTTP client: {err}"),
            ))
        })?;
        Ok(Self {
            client,
            base_url: config.base_url.clone(),
            debug: config.debug,
        })
    }

    fn endpoint(&self, path: &str) -> String {
        format!(
            "{}/{}",
            self.base_url.trim_end_matches('/'),
            path.trim_start_matches('/')
        )
    }

    /// POST a JSON body and deserialize the envelope's `data` field into `T`.
    pub(crate) fn post<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<T, Error> {
        let data = self
            .post_envelope(path, body)?
            .ok_or_else(|| Error::decode("API response is missing `data`"))?;
        serde_json::from_value(data)
            .map_err(|err| Error::decode(format!("Failed to deserialize API response: {err}")))
    }

    /// POST a JSON body expecting a success envelope; ignore `data` (void endpoints).
    pub(crate) fn post_void(&self, path: &str, body: &Value) -> Result<(), Error> {
        self.post_envelope(path, body)?;
        Ok(())
    }

    /// Send a POST request and return the `data` field of the success envelope
    /// (`None` when `data` is absent).
    fn post_envelope(&self, path: &str, body: &Value) -> Result<Option<Value>, Error> {
        let url = self.endpoint(path);
        if self.debug {
            eprintln!("[SDK Request] POST {url}");
        }
        let payload = serde_json::to_string(body)
            .map_err(|err| Error::decode(format!("Failed to serialize request body: {err}")))?;

        let request = self
            .client
            .post(&url)
            .header(CONTENT_TYPE, "application/json")
            .header(USER_AGENT, user_agent())
            .header("X-SDK-Name", SDK_NAME)
            .header("X-SDK-Version", SDK_VERSION)
            .header("X-SDK-Language", SDK_LANGUAGE)
            .body(payload);

        let response = request.send().map_err(map_transport_error)?;
        let status = response.status().as_u16();
        let text = response.text().map_err(|err| {
            Error::http(
                SdkError::new(
                    ErrorCode::HttpNetworkError,
                    format!("Failed to read response body: {err}"),
                )
                .with_http_status(0),
            )
        })?;

        let parsed = serde_json::from_str::<Value>(&text).ok();

        if (200..300).contains(&status) {
            let Some(value) = parsed else {
                return Err(Error::decode(format!(
                    "Failed to parse API response: {text}"
                )));
            };
            return handle_envelope(value, status);
        }

        // Non-2xx with a `{ code, message }` envelope is an API error response.
        if let Some(value) = parsed {
            if let Some(code) = value.get("code").and_then(Value::as_i64) {
                let message = value
                    .get("message")
                    .and_then(Value::as_str)
                    .filter(|message| !message.is_empty())
                    .unwrap_or("Unknown error");
                let trace_id = value.get("traceId").and_then(Value::as_str);
                return Err(Error::api(SdkError::from_api_response(
                    code, message, status, trace_id,
                )));
            }
        }

        Err(Error::http(error_from_http_status(status)))
    }
}

/// Unwrap a 2xx response envelope: `code` 0 or 200 means success.
fn handle_envelope(value: Value, status: u16) -> Result<Option<Value>, Error> {
    let Some(object) = value.as_object() else {
        return Err(Error::decode("Unexpected API response: not a JSON object"));
    };
    let Some(code_value) = object.get("code") else {
        return Err(Error::decode("Unexpected API response: missing `code`"));
    };
    let Some(code) = code_value.as_i64() else {
        return Err(Error::decode(
            "Unexpected API response: `code` is not an integer",
        ));
    };

    if code == 0 || code == 200 {
        return Ok(object.get("data").cloned());
    }

    let message = object.get("message").and_then(Value::as_str).unwrap_or("");
    let trace_id = object.get("traceId").and_then(Value::as_str);
    Err(Error::api(SdkError::from_api_response(
        code, message, status, trace_id,
    )))
}

/// Map a transport failure to an SDK error (timeouts are retryable).
fn map_transport_error(err: reqwest::Error) -> Error {
    if err.is_timeout() {
        return Error::http(
            SdkError::new(ErrorCode::HttpTimeout, "Request timeout").with_http_status(408),
        );
    }
    Error::http(
        SdkError::new(ErrorCode::HttpNetworkError, format!("Network error: {err}"))
            .with_http_status(0),
    )
}

/// Build an SDK error for an HTTP error status without an API envelope,
/// mirroring the status table in Node `http.ts`.
fn error_from_http_status(status: u16) -> SdkError {
    let message = match status {
        400 => "Bad request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not found",
        429 => "Rate limit exceeded",
        500 => "Internal server error",
        502 => "Bad gateway",
        503 => "Service unavailable",
        504 => "Gateway timeout",
        _ => {
            let code = if status >= 500 {
                ErrorCode::ApiServerError
            } else {
                ErrorCode::ApiError
            };
            return SdkError::new(code, format!("HTTP {status}")).with_http_status(status);
        }
    };
    let code = if status >= 500 {
        ErrorCode::ApiServerError
    } else {
        ErrorCode::ApiError
    };
    SdkError::new(code, message).with_http_status(status)
}
