#![allow(non_camel_case_types, unused_variables, dead_code)]
//! # OpenDEX Backend API v2 SDK
//!
//! The official Rust SDK for the OpenDEX Backend API v2.
//!
//! ## Getting Started
//!
//! ```rust
//! use opendex::prelude::*;
//!
//! #[tokio::main]
//! async fn main() {
//!     let config = ClientConfig {
//!         token: Some("<token>".to_string()),
//!         ..Default::default()
//!     };
//!     let client = ApiClient::new(config).expect("Failed to build client");
//!     client
//!         .auth_v_2
//!         .auth_challenge(
//!             &AuthChallengeWeb3OnlyRequest {
//!                 method: AuthChallengeMethod::Web3,
//!                 web_3: AuthChallengeWeb3Request {
//!                     address: "address".to_string(),
//!                     chain: Chain::Sol,
//!                     chain_id: None,
//!                     domain: None,
//!                     signature_protocol: SignatureProtocol::EvmPersonalSign,
//!                 },
//!             },
//!             None,
//!         )
//!         .await;
//! }
//! ```
//!
//! ## Modules
//!
//! - [`api`] - Core API types and models
//! - [`client`] - Client implementations
//! - [`config`] - Configuration options
//! - [`core`] - Core utilities and infrastructure
//! - [`error`] - Error types and handling
//! - [`prelude`] - Common imports for convenience

pub mod api;
pub mod client;
pub mod config;
pub mod core;
pub mod error;
pub mod prelude;

pub use api::*;
pub use client::*;
pub use config::*;
pub use core::*;
pub use error::{ApiError, BuildError};
pub use sdk_error::{ErrorLayer, SdkError};

pub mod realtime;
pub mod rest_snapshot;

pub use realtime::{
    canonical, clock, errors, protocol, rules, session, standard_rules, topics_generated,
    transport, types_generated,
};
pub mod rest_pagination;
pub mod sdk;
pub mod sdk_error;
pub mod withdrawals;
