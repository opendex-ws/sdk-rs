pub use crate::prelude::*;

/// Full user/account page payload.
///
/// Aggregates the user's profile, wallets, favourited tokens, trade config presets,
/// settings, referral code, commission summary, fee rates for all supported chains,
/// Telegram login status, and Telegram chat list. All sub-queries run concurrently.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UserPageResponse {
    #[serde(rename = "commissionsSummary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commissions_summary: Option<CommissionSummaryResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favourites: Option<PaginatedFavouriteResponse>,
    /// Fee rates for all supported chains (ETH, SOL, BASE, BSC). Each entry includes
    /// system fee rate, affiliate rate, cashback rate, and available cashback balance.
    #[serde(rename = "feeRates")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_rates: Option<Vec<ChainFeeRateResponse>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<ProfileResponse>,
    #[serde(rename = "referralCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referral_code: Option<ReferralCodeResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<SettingsResponse>,
    #[serde(rename = "telegramChats")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telegram_chats: Option<TelegramChatsResponse>,
    #[serde(rename = "telegramStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telegram_status: Option<LoginStatusResponse>,
    #[serde(rename = "tradeConfigs")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_configs: Option<TradeConfigsResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<WalletsResponse>,
}

impl UserPageResponse {
    pub fn builder() -> UserPageResponseBuilder {
        <UserPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserPageResponseBuilder {
    commissions_summary: Option<CommissionSummaryResponse>,
    favourites: Option<PaginatedFavouriteResponse>,
    fee_rates: Option<Vec<ChainFeeRateResponse>>,
    profile: Option<ProfileResponse>,
    referral_code: Option<ReferralCodeResponse>,
    settings: Option<SettingsResponse>,
    telegram_chats: Option<TelegramChatsResponse>,
    telegram_status: Option<LoginStatusResponse>,
    trade_configs: Option<TradeConfigsResponse>,
    wallets: Option<WalletsResponse>,
}

impl UserPageResponseBuilder {
    pub fn commissions_summary(mut self, value: CommissionSummaryResponse) -> Self {
        self.commissions_summary = Some(value);
        self
    }

    pub fn favourites(mut self, value: PaginatedFavouriteResponse) -> Self {
        self.favourites = Some(value);
        self
    }

    pub fn fee_rates(mut self, value: Vec<ChainFeeRateResponse>) -> Self {
        self.fee_rates = Some(value);
        self
    }

    pub fn profile(mut self, value: ProfileResponse) -> Self {
        self.profile = Some(value);
        self
    }

    pub fn referral_code(mut self, value: ReferralCodeResponse) -> Self {
        self.referral_code = Some(value);
        self
    }

    pub fn settings(mut self, value: SettingsResponse) -> Self {
        self.settings = Some(value);
        self
    }

    pub fn telegram_chats(mut self, value: TelegramChatsResponse) -> Self {
        self.telegram_chats = Some(value);
        self
    }

    pub fn telegram_status(mut self, value: LoginStatusResponse) -> Self {
        self.telegram_status = Some(value);
        self
    }

    pub fn trade_configs(mut self, value: TradeConfigsResponse) -> Self {
        self.trade_configs = Some(value);
        self
    }

    pub fn wallets(mut self, value: WalletsResponse) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserPageResponse`].
    pub fn build(self) -> Result<UserPageResponse, BuildError> {
        Ok(UserPageResponse {
            commissions_summary: self.commissions_summary,
            favourites: self.favourites,
            fee_rates: self.fee_rates,
            profile: self.profile,
            referral_code: self.referral_code,
            settings: self.settings,
            telegram_chats: self.telegram_chats,
            telegram_status: self.telegram_status,
            trade_configs: self.trade_configs,
            wallets: self.wallets,
        })
    }
}
