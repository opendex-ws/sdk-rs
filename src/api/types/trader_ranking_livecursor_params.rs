pub use crate::prelude::*;

/// Parameters for trader rankings. `chain` and `timeRange` select the ranking; optional filters constrain PnL, win rate, buy and sell counts, latest-swap age, and labeled-wallet platforms. `endCursor` selects the page to retrieve.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TraderRankingLivecursorParams {
    /// Highest buy count to include. Omit it for no upper bound.
    #[serde(rename = "buyCountMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_count_max: Option<i64>,
    /// Lowest buy count to include. Omit it for no lower bound.
    #[serde(rename = "buyCountMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_count_min: Option<i64>,
    /// Chain to rank traders on.
    pub chain: Chain,
    /// Cursor for the page to fetch. Omit it for the first page.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Highest age of the latest swap to include, in minutes. Omit it for no upper bound.
    #[serde(rename = "latestSwapAgeMinutesMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_swap_age_minutes_max: Option<i64>,
    /// Lowest age of the latest swap to include, in minutes. Omit it for no lower bound.
    #[serde(rename = "latestSwapAgeMinutesMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_swap_age_minutes_min: Option<i64>,
    /// Highest PnL in USD to include. Omit it for no upper bound.
    #[serde(rename = "pnlUsdMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pnl_usd_max: Option<f64>,
    /// Lowest PnL in USD to include. Omit it for no lower bound.
    #[serde(rename = "pnlUsdMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pnl_usd_min: Option<f64>,
    /// Highest sell count to include. Omit it for no upper bound.
    #[serde(rename = "sellCountMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_count_max: Option<i64>,
    /// Lowest sell count to include. Omit it for no lower bound.
    #[serde(rename = "sellCountMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_count_min: Option<i64>,
    /// Platforms to include (`FOMO`, `PUMPFUN`, `KOL`), comma separated. Omit it or leave it empty for the global ranking. Labeled-wallet identity is returned on every ranking row, not only when this filter is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<String>>,
    /// Window the ranking is based on.
    #[serde(rename = "timeRange")]
    pub time_range: WalletTimeRange,
    /// Highest win rate to include. Omit it for no upper bound.
    #[serde(rename = "winRatePctMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub win_rate_pct_max: Option<f64>,
    /// Lowest win rate to include. Omit it for no lower bound.
    #[serde(rename = "winRatePctMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub win_rate_pct_min: Option<f64>,
}

impl TraderRankingLivecursorParams {
    pub fn builder() -> TraderRankingLivecursorParamsBuilder {
        <TraderRankingLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderRankingLivecursorParamsBuilder {
    buy_count_max: Option<i64>,
    buy_count_min: Option<i64>,
    chain: Option<Chain>,
    end_cursor: Option<String>,
    latest_swap_age_minutes_max: Option<i64>,
    latest_swap_age_minutes_min: Option<i64>,
    pnl_usd_max: Option<f64>,
    pnl_usd_min: Option<f64>,
    sell_count_max: Option<i64>,
    sell_count_min: Option<i64>,
    sources: Option<Vec<String>>,
    time_range: Option<WalletTimeRange>,
    win_rate_pct_max: Option<f64>,
    win_rate_pct_min: Option<f64>,
}

impl TraderRankingLivecursorParamsBuilder {
    pub fn buy_count_max(mut self, value: i64) -> Self {
        self.buy_count_max = Some(value);
        self
    }

    pub fn buy_count_min(mut self, value: i64) -> Self {
        self.buy_count_min = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn latest_swap_age_minutes_max(mut self, value: i64) -> Self {
        self.latest_swap_age_minutes_max = Some(value);
        self
    }

    pub fn latest_swap_age_minutes_min(mut self, value: i64) -> Self {
        self.latest_swap_age_minutes_min = Some(value);
        self
    }

    pub fn pnl_usd_max(mut self, value: f64) -> Self {
        self.pnl_usd_max = Some(value);
        self
    }

    pub fn pnl_usd_min(mut self, value: f64) -> Self {
        self.pnl_usd_min = Some(value);
        self
    }

    pub fn sell_count_max(mut self, value: i64) -> Self {
        self.sell_count_max = Some(value);
        self
    }

    pub fn sell_count_min(mut self, value: i64) -> Self {
        self.sell_count_min = Some(value);
        self
    }

    pub fn sources(mut self, value: Vec<String>) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn time_range(mut self, value: WalletTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    pub fn win_rate_pct_max(mut self, value: f64) -> Self {
        self.win_rate_pct_max = Some(value);
        self
    }

    pub fn win_rate_pct_min(mut self, value: f64) -> Self {
        self.win_rate_pct_min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderRankingLivecursorParams`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](TraderRankingLivecursorParamsBuilder::chain)
    /// - [`time_range`](TraderRankingLivecursorParamsBuilder::time_range)
    pub fn build(self) -> Result<TraderRankingLivecursorParams, BuildError> {
        Ok(TraderRankingLivecursorParams {
            buy_count_max: self.buy_count_max,
            buy_count_min: self.buy_count_min,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            end_cursor: self.end_cursor,
            latest_swap_age_minutes_max: self.latest_swap_age_minutes_max,
            latest_swap_age_minutes_min: self.latest_swap_age_minutes_min,
            pnl_usd_max: self.pnl_usd_max,
            pnl_usd_min: self.pnl_usd_min,
            sell_count_max: self.sell_count_max,
            sell_count_min: self.sell_count_min,
            sources: self.sources,
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
            win_rate_pct_max: self.win_rate_pct_max,
            win_rate_pct_min: self.win_rate_pct_min,
        })
    }
}
