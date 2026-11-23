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
    ApiClient, AuthV2Client, AvatarV2Client, BotsV2Client, CustomSignalsV2Client, HistoryV2Client,
    MarketplaceV2Client, PagesV2Client, PolymarketV2Client, ProfilesV2Client, ReferralV2Client,
    RingsV2Client, ScannerV2Client, TokenV2Client, TradeV2Client, TraderAnalyticsV2Client,
    TwitterV2Client, UserV2Client, VenueFundingV2Client, WalletsV2Client, WatchlistV2Client,
};
pub use types::*;
