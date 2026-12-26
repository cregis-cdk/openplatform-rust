//! SDK configuration.

use std::fmt;
use std::time::Duration;

use crate::error::{Error, ErrorCode, SdkError};
use crate::signature::is_valid_uuid;

/// Default request timeout (30 seconds), matching the Node.js SDK.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// Default callback timestamp tolerance (5 minutes in milliseconds).
pub const DEFAULT_CALLBACK_TIMESTAMP_TOLERANCE_MS: u64 = 5 * 60 * 1000;

/// Configuration for [`crate::CregisCdkClient`].
///
/// Construct with [`SdkConfig::builder`] (validates on [`SdkConfigBuilder::build`])
/// or with [`SdkConfig::new`] followed by [`SdkConfig::validate`].
#[derive(Clone)]
pub struct SdkConfig {
    /// Base URL of the OpenPlatform gateway (e.g. `https://custody-sit.cregis.ae/openplatform`).
    pub base_url: String,
    /// Application ID (must be a valid UUID).
    pub app_id: String,
    /// Application secret used to compute request signatures.
    pub app_secret: String,
    /// Per-request timeout. Defaults to 30 seconds.
    pub timeout: Duration,
    /// Enable debug logging (stderr).
    pub debug: bool,
    /// Max allowed clock skew for callback `X-Timestamp` (milliseconds).
    /// Defaults to 5 minutes. Set to `0` to disable the replay window.
    pub callback_timestamp_tolerance_ms: u64,
}

impl fmt::Debug for SdkConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SdkConfig")
            .field("base_url", &self.base_url)
            .field("app_id", &self.app_id)
            .field("app_secret", &"***")
            .field("timeout", &self.timeout)
            .field("debug", &self.debug)
            .field(
                "callback_timestamp_tolerance_ms",
                &self.callback_timestamp_tolerance_ms,
            )
            .finish()
    }
}

impl SdkConfig {
    /// Create a configuration with the default timeout and callback tolerance.
    ///
    /// The configuration is not validated until [`SdkConfig::validate`] or
    /// [`crate::CregisCdkClient::new`] is called. Prefer [`SdkConfig::builder`].
    pub fn new(
        base_url: impl Into<String>,
        app_id: impl Into<String>,
        app_secret: impl Into<String>,
    ) -> Self {
        Self {
            base_url: base_url.into(),
            app_id: app_id.into(),
            app_secret: app_secret.into(),
            timeout: DEFAULT_TIMEOUT,
            debug: false,
            callback_timestamp_tolerance_ms: DEFAULT_CALLBACK_TIMESTAMP_TOLERANCE_MS,
        }
    }

    /// Start building a configuration.
    pub fn builder() -> SdkConfigBuilder {
        SdkConfigBuilder::default()
    }

    /// Validate the configuration, mirroring the Node.js SDK constructor checks.
    pub fn validate(&self) -> Result<(), Error> {
        if self.base_url.is_empty() {
            return Err(Error::config(SdkError::new(
                ErrorCode::ConfigMissingBaseUrl,
                "baseUrl is required",
            )));
        }
        if self.app_id.is_empty() {
            return Err(Error::config(SdkError::new(
                ErrorCode::ConfigMissingAppId,
                "appId is required",
            )));
        }
        if !is_valid_uuid(&self.app_id) {
            return Err(Error::config(SdkError::new(
                ErrorCode::ConfigInvalidAppId,
                "appId must be a valid UUID",
            )));
        }
        if self.app_secret.is_empty() {
            return Err(Error::config(SdkError::new(
                ErrorCode::ConfigMissingAppSecret,
                "appSecret is required",
            )));
        }
        Ok(())
    }
}

/// Builder for [`SdkConfig`].
#[derive(Debug, Clone, Default)]
pub struct SdkConfigBuilder {
    base_url: Option<String>,
    app_id: Option<String>,
    app_secret: Option<String>,
    timeout: Option<Duration>,
    debug: Option<bool>,
    callback_timestamp_tolerance_ms: Option<u64>,
}

impl SdkConfigBuilder {
    /// Set the gateway base URL.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Set the application ID (UUID).
    pub fn app_id(mut self, app_id: impl Into<String>) -> Self {
        self.app_id = Some(app_id.into());
        self
    }

    /// Set the application secret.
    pub fn app_secret(mut self, app_secret: impl Into<String>) -> Self {
        self.app_secret = Some(app_secret.into());
        self
    }

    /// Set the request timeout (default 30s).
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Set the request timeout in milliseconds.
    pub fn timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.timeout = Some(Duration::from_millis(timeout_ms));
        self
    }

    /// Enable or disable debug logging.
    pub fn debug(mut self, debug: bool) -> Self {
        self.debug = Some(debug);
        self
    }

    /// Set the callback `X-Timestamp` tolerance in milliseconds (default 5 minutes).
    /// Set to `0` to disable the replay window.
    pub fn callback_timestamp_tolerance_ms(mut self, tolerance_ms: u64) -> Self {
        self.callback_timestamp_tolerance_ms = Some(tolerance_ms);
        self
    }

    /// Build and validate the configuration.
    pub fn build(self) -> Result<SdkConfig, Error> {
        let config = SdkConfig {
            base_url: self.base_url.unwrap_or_default(),
            app_id: self.app_id.unwrap_or_default(),
            app_secret: self.app_secret.unwrap_or_default(),
            timeout: self.timeout.unwrap_or(DEFAULT_TIMEOUT),
            debug: self.debug.unwrap_or(false),
            callback_timestamp_tolerance_ms: self
                .callback_timestamp_tolerance_ms
                .unwrap_or(DEFAULT_CALLBACK_TIMESTAMP_TOLERANCE_MS),
        };
        config.validate()?;
        Ok(config)
    }
}
