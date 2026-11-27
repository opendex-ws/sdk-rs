//! Service clients and API endpoints
//!
//! This module contains client implementations for:
//!
//! - **Auth v2**
//! - **Avatar v2**
//! - **Bots v2**
//! - **Custom signals v2**
//! - **History v2**
//! - **Marketplace v2**
//! - **Pages v2**
//! - **Profiles v2**
//! - **Referral v2**
//! - **Rings v2**
//! - **Scanner v2**
//! - **Token v2**
//! - **Trade v2**
//! - **Trader Analytics v2**
//! - **Twitter v2**
//! - **User v2**
//! - **Venue funding v2**
//! - **Polymarket v2**
//! - **Wallets v2**
//! - **Watchlist v2**

use crate::{ClientConfig, ApiError};

pub mod auth_v_2;
pub mod avatar_v_2;
pub mod bots_v_2;
pub mod custom_signals_v_2;
pub mod history_v_2;
pub mod marketplace_v_2;
pub mod pages_v_2;
pub mod profiles_v_2;
pub mod referral_v_2;
pub mod rings_v_2;
pub mod scanner_v_2;
pub mod token_v_2;
pub mod trade_v_2;
pub mod trader_analytics_v_2;
pub mod twitter_v_2;
pub mod user_v_2;
pub mod venue_funding_v_2;
pub mod polymarket_v_2;
pub mod wallets_v_2;
pub mod watchlist_v_2;
pub struct ApiClient {
    pub config: ClientConfig,
    pub auth_v_2: AuthV2Client,
    pub avatar_v_2: AvatarV2Client,
    pub bots_v_2: BotsV2Client,
    pub custom_signals_v_2: CustomSignalsV2Client,
    pub history_v_2: HistoryV2Client,
    pub marketplace_v_2: MarketplaceV2Client,
    pub pages_v_2: PagesV2Client,
    pub profiles_v_2: ProfilesV2Client,
    pub referral_v_2: ReferralV2Client,
    pub rings_v_2: RingsV2Client,
    pub scanner_v_2: ScannerV2Client,
    pub token_v_2: TokenV2Client,
    pub trade_v_2: TradeV2Client,
    pub trader_analytics_v_2: TraderAnalyticsV2Client,
    pub twitter_v_2: TwitterV2Client,
    pub user_v_2: UserV2Client,
    pub venue_funding_v_2: VenueFundingV2Client,
    pub polymarket_v_2: PolymarketV2Client,
    pub wallets_v_2: WalletsV2Client,
    pub watchlist_v_2: WatchlistV2Client,
}

impl ApiClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            config: config.clone(),
            auth_v_2: AuthV2Client::new(config.clone())?,
            avatar_v_2: AvatarV2Client::new(config.clone())?,
            bots_v_2: BotsV2Client::new(config.clone())?,
            custom_signals_v_2: CustomSignalsV2Client::new(config.clone())?,
            history_v_2: HistoryV2Client::new(config.clone())?,
            marketplace_v_2: MarketplaceV2Client::new(config.clone())?,
            pages_v_2: PagesV2Client::new(config.clone())?,
            profiles_v_2: ProfilesV2Client::new(config.clone())?,
            referral_v_2: ReferralV2Client::new(config.clone())?,
            rings_v_2: RingsV2Client::new(config.clone())?,
            scanner_v_2: ScannerV2Client::new(config.clone())?,
            token_v_2: TokenV2Client::new(config.clone())?,
            trade_v_2: TradeV2Client::new(config.clone())?,
            trader_analytics_v_2: TraderAnalyticsV2Client::new(config.clone())?,
            twitter_v_2: TwitterV2Client::new(config.clone())?,
            user_v_2: UserV2Client::new(config.clone())?,
            venue_funding_v_2: VenueFundingV2Client::new(config.clone())?,
            polymarket_v_2: PolymarketV2Client::new(config.clone())?,
            wallets_v_2: WalletsV2Client::new(config.clone())?,
            watchlist_v_2: WatchlistV2Client::new(config.clone())?
        })
    }

}

pub use auth_v_2::AuthV2Client;
pub use avatar_v_2::AvatarV2Client;
pub use bots_v_2::BotsV2Client;
pub use custom_signals_v_2::CustomSignalsV2Client;
pub use history_v_2::HistoryV2Client;
pub use marketplace_v_2::MarketplaceV2Client;
pub use pages_v_2::PagesV2Client;
pub use profiles_v_2::ProfilesV2Client;
pub use referral_v_2::ReferralV2Client;
pub use rings_v_2::RingsV2Client;
pub use scanner_v_2::ScannerV2Client;
pub use token_v_2::TokenV2Client;
pub use trade_v_2::TradeV2Client;
pub use trader_analytics_v_2::TraderAnalyticsV2Client;
pub use twitter_v_2::TwitterV2Client;
pub use user_v_2::UserV2Client;
pub use venue_funding_v_2::VenueFundingV2Client;
pub use polymarket_v_2::PolymarketV2Client;
pub use wallets_v_2::WalletsV2Client;
pub use watchlist_v_2::WatchlistV2Client;
