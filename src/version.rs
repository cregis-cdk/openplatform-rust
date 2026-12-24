//! SDK identification constants.
//!
//! The gateway records these (from the `User-Agent` / `X-SDK-*` headers) in its
//! API logs, so keep them in sync with `Cargo.toml`.

/// Package / SDK identifier reported to the gateway.
pub const SDK_NAME: &str = "github.com/cregis-kit/openplatform-rust";

/// Package version — bump together with `Cargo.toml`.
pub const SDK_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Implementation language reported to the gateway.
pub const SDK_LANGUAGE: &str = "rust";

/// `User-Agent` header value: `name/version (language)`.
pub fn user_agent() -> String {
    format!("{SDK_NAME}/{SDK_VERSION} ({SDK_LANGUAGE})")
}
