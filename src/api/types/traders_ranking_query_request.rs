pub use crate::prelude::*;

/// Query parameters for traders_ranking
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradersRankingQueryRequest {
    /// Chain to rank traders on.
    pub chain: Chain,
    /// Window the ranking is measured over.
    #[serde(rename = "timeRange")]
    pub time_range: WalletTimeRange,
    /// Cursor from a previous page. Omit it for the first page. Each page holds 30 traders and the size cannot be changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Inclusive minimum profit or loss in USD. Omit it for no minimum.
    #[serde(rename = "pnlUsdMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub pnl_usd_min: Option<f64>,
    /// Inclusive maximum profit or loss in USD. Omit it for no maximum.
    #[serde(rename = "pnlUsdMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub pnl_usd_max: Option<f64>,
    /// Inclusive minimum win rate. Omit it for no minimum.
    #[serde(rename = "winRatePctMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub win_rate_pct_min: Option<f64>,
    /// Inclusive maximum win rate. Omit it for no maximum.
    #[serde(rename = "winRatePctMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub win_rate_pct_max: Option<f64>,
    /// Inclusive minimum number of buys. Omit it for no minimum.
    #[serde(rename = "buyCountMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_count_min: Option<i64>,
    /// Inclusive maximum number of buys. Omit it for no maximum.
    #[serde(rename = "buyCountMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_count_max: Option<i64>,
    /// Inclusive minimum number of sells. Omit it for no minimum.
    #[serde(rename = "sellCountMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_count_min: Option<i64>,
    /// Inclusive maximum number of sells. Omit it for no maximum.
    #[serde(rename = "sellCountMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_count_max: Option<i64>,
    /// Inclusive minimum whole minutes since the trader's last swap. Omit it for no minimum.
    #[serde(rename = "latestSwapAgeMinutesMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_swap_age_minutes_min: Option<i64>,
    /// Inclusive maximum whole minutes since the trader's last swap. Omit it for no maximum.
    #[serde(rename = "latestSwapAgeMinutesMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_swap_age_minutes_max: Option<i64>,
    /// Platforms to include (`FOMO`, `PUMPFUN`, `KOL`), comma separated. Omit it or leave it empty for the global ranking. Labeled-wallet identity is returned on every ranking row, not only when this filter is set.
    pub sources: Vec<Option<String>>,
}

impl TradersRankingQueryRequest {
    pub fn builder() -> TradersRankingQueryRequestBuilder {
        <TradersRankingQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradersRankingQueryRequestBuilder {
    chain: Option<Chain>,
    time_range: Option<WalletTimeRange>,
    cursor: Option<String>,
    pnl_usd_min: Option<f64>,
    pnl_usd_max: Option<f64>,
    win_rate_pct_min: Option<f64>,
    win_rate_pct_max: Option<f64>,
    buy_count_min: Option<i64>,
    buy_count_max: Option<i64>,
    sell_count_min: Option<i64>,
    sell_count_max: Option<i64>,
    latest_swap_age_minutes_min: Option<i64>,
    latest_swap_age_minutes_max: Option<i64>,
    sources: Option<Vec<Option<String>>>,
}

impl TradersRankingQueryRequestBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn time_range(mut self, value: WalletTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn pnl_usd_min(mut self, value: f64) -> Self {
        self.pnl_usd_min = Some(value);
        self
    }

    pub fn pnl_usd_max(mut self, value: f64) -> Self {
        self.pnl_usd_max = Some(value);
        self
    }

    pub fn win_rate_pct_min(mut self, value: f64) -> Self {
        self.win_rate_pct_min = Some(value);
        self
    }

    pub fn win_rate_pct_max(mut self, value: f64) -> Self {
        self.win_rate_pct_max = Some(value);
        self
    }

    pub fn buy_count_min(mut self, value: i64) -> Self {
        self.buy_count_min = Some(value);
        self
    }

    pub fn buy_count_max(mut self, value: i64) -> Self {
        self.buy_count_max = Some(value);
        self
    }

    pub fn sell_count_min(mut self, value: i64) -> Self {
        self.sell_count_min = Some(value);
        self
    }

    pub fn sell_count_max(mut self, value: i64) -> Self {
        self.sell_count_max = Some(value);
        self
    }

    pub fn latest_swap_age_minutes_min(mut self, value: i64) -> Self {
        self.latest_swap_age_minutes_min = Some(value);
        self
    }

    pub fn latest_swap_age_minutes_max(mut self, value: i64) -> Self {
        self.latest_swap_age_minutes_max = Some(value);
        self
    }

    pub fn sources(mut self, value: Vec<Option<String>>) -> Self {
        self.sources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradersRankingQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](TradersRankingQueryRequestBuilder::chain)
    /// - [`time_range`](TradersRankingQueryRequestBuilder::time_range)
    /// - [`sources`](TradersRankingQueryRequestBuilder::sources)
    pub fn build(self) -> Result<TradersRankingQueryRequest, BuildError> {
        Ok(TradersRankingQueryRequest {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
            cursor: self.cursor,
            pnl_usd_min: self.pnl_usd_min,
            pnl_usd_max: self.pnl_usd_max,
            win_rate_pct_min: self.win_rate_pct_min,
            win_rate_pct_max: self.win_rate_pct_max,
            buy_count_min: self.buy_count_min,
            buy_count_max: self.buy_count_max,
            sell_count_min: self.sell_count_min,
            sell_count_max: self.sell_count_max,
            latest_swap_age_minutes_min: self.latest_swap_age_minutes_min,
            latest_swap_age_minutes_max: self.latest_swap_age_minutes_max,
            sources: self
                .sources
                .ok_or_else(|| BuildError::missing_field("sources"))?,
        })
    }
}
