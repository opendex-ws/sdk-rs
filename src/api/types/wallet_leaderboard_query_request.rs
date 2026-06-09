pub use crate::prelude::*;

/// Query parameters for wallet_leaderboard
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WalletLeaderboardQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(rename = "timeRange")]
    pub time_range: WalletTimeRange,
    pub chain: SupportedChainName,
    #[serde(rename = "minPnl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_pnl: Option<f64>,
    #[serde(rename = "maxPnl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_pnl: Option<f64>,
    #[serde(rename = "minWinRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_win_rate: Option<f64>,
    #[serde(rename = "maxWinRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_win_rate: Option<f64>,
    #[serde(rename = "minBuys")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_buys: Option<i64>,
    #[serde(rename = "maxBuys")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_buys: Option<i64>,
    #[serde(rename = "minSells")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_sells: Option<i64>,
    #[serde(rename = "maxSells")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_sells: Option<i64>,
    #[serde(rename = "minLastSwapMinutesAgo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_last_swap_minutes_ago: Option<i64>,
    #[serde(rename = "maxLastSwapMinutesAgo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_last_swap_minutes_ago: Option<i64>,
    #[serde(rename = "walletAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_address: Option<Address>,
}

impl WalletLeaderboardQueryRequest {
    pub fn builder() -> WalletLeaderboardQueryRequestBuilder {
        <WalletLeaderboardQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletLeaderboardQueryRequestBuilder {
    page: Option<i64>,
    time_range: Option<WalletTimeRange>,
    chain: Option<SupportedChainName>,
    min_pnl: Option<f64>,
    max_pnl: Option<f64>,
    min_win_rate: Option<f64>,
    max_win_rate: Option<f64>,
    min_buys: Option<i64>,
    max_buys: Option<i64>,
    min_sells: Option<i64>,
    max_sells: Option<i64>,
    min_last_swap_minutes_ago: Option<i64>,
    max_last_swap_minutes_ago: Option<i64>,
    wallet_address: Option<Address>,
}

impl WalletLeaderboardQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn time_range(mut self, value: WalletTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn min_pnl(mut self, value: f64) -> Self {
        self.min_pnl = Some(value);
        self
    }

    pub fn max_pnl(mut self, value: f64) -> Self {
        self.max_pnl = Some(value);
        self
    }

    pub fn min_win_rate(mut self, value: f64) -> Self {
        self.min_win_rate = Some(value);
        self
    }

    pub fn max_win_rate(mut self, value: f64) -> Self {
        self.max_win_rate = Some(value);
        self
    }

    pub fn min_buys(mut self, value: i64) -> Self {
        self.min_buys = Some(value);
        self
    }

    pub fn max_buys(mut self, value: i64) -> Self {
        self.max_buys = Some(value);
        self
    }

    pub fn min_sells(mut self, value: i64) -> Self {
        self.min_sells = Some(value);
        self
    }

    pub fn max_sells(mut self, value: i64) -> Self {
        self.max_sells = Some(value);
        self
    }

    pub fn min_last_swap_minutes_ago(mut self, value: i64) -> Self {
        self.min_last_swap_minutes_ago = Some(value);
        self
    }

    pub fn max_last_swap_minutes_ago(mut self, value: i64) -> Self {
        self.max_last_swap_minutes_ago = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletLeaderboardQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`time_range`](WalletLeaderboardQueryRequestBuilder::time_range)
    /// - [`chain`](WalletLeaderboardQueryRequestBuilder::chain)
    pub fn build(self) -> Result<WalletLeaderboardQueryRequest, BuildError> {
        Ok(WalletLeaderboardQueryRequest {
            page: self.page,
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            min_pnl: self.min_pnl,
            max_pnl: self.max_pnl,
            min_win_rate: self.min_win_rate,
            max_win_rate: self.max_win_rate,
            min_buys: self.min_buys,
            max_buys: self.max_buys,
            min_sells: self.min_sells,
            max_sells: self.max_sells,
            min_last_swap_minutes_ago: self.min_last_swap_minutes_ago,
            max_last_swap_minutes_ago: self.max_last_swap_minutes_ago,
            wallet_address: self.wallet_address,
        })
    }
}
