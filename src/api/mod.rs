//! API client and types for the OpenDEX Backend API v2
//!
//! This module contains all the API definitions including request/response types
//! and client implementations for interacting with the API.
//!
//! ## Modules
//!
//! - [`resources`] - Service clients and endpoints
//! - [`types`] - Request, response, and model types

pub mod resources;
pub mod types;

pub use resources::{
    AccountV2Client, ApiClient, AutobuyV2Client, CallersV2Client, CopytradeV2Client, PagesV2Client,
    ReferralV2Client, ScannerV2Client, TelegramV2Client, TokenV2Client, TradeV2Client,
    UserListV2Client, UserV2Client, WalletV2Client, WatchlistV2Client,
};
pub use types::*;
