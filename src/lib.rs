//! # Cregis OpenPlatform Rust SDK
//!
//! Official synchronous Rust SDK for the Cregis Custody OpenPlatform API.
//!
//! Covers OAuth authorization, treasury units, addresses, coins / fund control
//! / whitelist, payout / pooling, approval tasks, merchants & users, boards,
//! transaction queries and callback signature verification.
//!
//! ## Example
//!
//! ```no_run
//! use openplatform_sdk::{CregisCdkClient, SdkConfig, GetAuthorizationUrlRequest};
//!
//! fn main() -> Result<(), openplatform_sdk::Error> {
//!     let config = SdkConfig::builder()
//!         .base_url("https://custody-sit.cregis.ae/openplatform")
//!         .app_id("00000000-0000-4000-8000-000000000000")
//!         .app_secret("test-app-secret")
//!         .build()?;
//!
//!     let client = CregisCdkClient::new(config)?;
//!
//!     let auth = client.get_authorization_url(&GetAuthorizationUrlRequest {
//!         state: Some("random-state".into()),
//!         ..Default::default()
//!     })?;
//!     println!("{}", auth.authorize_url);
//!     Ok(())
//! }
//! ```

pub mod callback;
pub mod client;
pub mod config;
pub mod custody_errors;
pub mod error;
pub mod signature;
pub mod types;
pub mod version;

mod http;

pub use callback::*;
pub use client::CregisCdkClient;

/// Deprecated alias for [`CregisCdkClient`].
#[deprecated(note = "use CregisCdkClient instead")]
pub type CregisClient = CregisCdkClient;
pub use config::*;
pub use custody_errors::*;
pub use error::*;
pub use signature::*;
pub use types::*;
pub use version::*;
