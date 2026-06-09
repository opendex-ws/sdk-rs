//! Service clients and API endpoints
//!
//! This module contains client implementations for:
//!
//! - **Account v2**
//! - **Autobuy v2**
//! - **Callers v2**
//! - **Copytrade v2**
//! - **Pages v2**
//! - **Referral v2**
//! - **Scanner v2**
//! - **Telegram v2**
//! - **Token v2**
//! - **Trade v2**
//! - **User List v2**
//! - **User v2**
//! - **Wallet v2**
//! - **Watchlist v2**

use crate::{ApiError, ClientConfig};

pub mod account_v2;
pub mod autobuy_v2;
pub mod callers_v2;
pub mod copytrade_v2;
pub mod pages_v2;
pub mod referral_v2;
pub mod scanner_v2;
pub mod telegram_v2;
pub mod token_v2;
pub mod trade_v2;
pub mod user_list_v2;
pub mod user_v2;
pub mod wallet_v2;
pub mod watchlist_v2;
pub struct ApiClient {
    pub config: ClientConfig,
    pub account_v2: AccountV2Client,
    pub autobuy_v2: AutobuyV2Client,
    pub callers_v2: CallersV2Client,
    pub copytrade_v2: CopytradeV2Client,
    pub pages_v2: PagesV2Client,
    pub referral_v2: ReferralV2Client,
    pub scanner_v2: ScannerV2Client,
    pub telegram_v2: TelegramV2Client,
    pub token_v2: TokenV2Client,
    pub trade_v2: TradeV2Client,
    pub user_list_v2: UserListV2Client,
    pub user_v2: UserV2Client,
    pub wallet_v2: WalletV2Client,
    pub watchlist_v2: WatchlistV2Client,
}

impl ApiClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            config: config.clone(),
            account_v2: AccountV2Client::new(config.clone())?,
            autobuy_v2: AutobuyV2Client::new(config.clone())?,
            callers_v2: CallersV2Client::new(config.clone())?,
            copytrade_v2: CopytradeV2Client::new(config.clone())?,
            pages_v2: PagesV2Client::new(config.clone())?,
            referral_v2: ReferralV2Client::new(config.clone())?,
            scanner_v2: ScannerV2Client::new(config.clone())?,
            telegram_v2: TelegramV2Client::new(config.clone())?,
            token_v2: TokenV2Client::new(config.clone())?,
            trade_v2: TradeV2Client::new(config.clone())?,
            user_list_v2: UserListV2Client::new(config.clone())?,
            user_v2: UserV2Client::new(config.clone())?,
            wallet_v2: WalletV2Client::new(config.clone())?,
            watchlist_v2: WatchlistV2Client::new(config.clone())?,
        })
    }
}

pub use account_v2::AccountV2Client;
pub use autobuy_v2::AutobuyV2Client;
pub use callers_v2::CallersV2Client;
pub use copytrade_v2::CopytradeV2Client;
pub use pages_v2::PagesV2Client;
pub use referral_v2::ReferralV2Client;
pub use scanner_v2::ScannerV2Client;
pub use telegram_v2::TelegramV2Client;
pub use token_v2::TokenV2Client;
pub use trade_v2::TradeV2Client;
pub use user_list_v2::UserListV2Client;
pub use user_v2::UserV2Client;
pub use wallet_v2::WalletV2Client;
pub use watchlist_v2::WatchlistV2Client;
