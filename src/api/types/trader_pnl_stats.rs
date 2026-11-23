pub use crate::prelude::*;

/// Aggregate realized trader performance statistics for the applicable reporting period, including USD PnL, win rate, trading volume, fees, transaction counts, and distinct tokens bought.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TraderPnlStats {
    /// Buys in the period. Adds to `tradeCount`.
    #[serde(rename = "buyCount")]
    pub buy_count: i64,
    /// Realized profit or loss in US dollars.
    #[serde(rename = "pnlUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub pnl_usd: f64,
    /// Exact decimal string for `pnlUsd`.
    #[serde(rename = "pnlUsdStr")]
    pub pnl_usd_str: String,
    /// Sells in the period. Adds to `tradeCount`.
    #[serde(rename = "sellCount")]
    pub sell_count: i64,
    /// Buy volume plus sell volume, in USD.
    #[serde(rename = "totalCostUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_cost_usd: f64,
    /// Exact decimal string for `totalCostUsd`.
    #[serde(rename = "totalCostUsdStr")]
    pub total_cost_usd_str: String,
    /// Total transaction fees in US dollars.
    #[serde(rename = "totalFeesUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_fees_usd: f64,
    /// Exact decimal string for `totalFeesUsd`.
    #[serde(rename = "totalFeesUsdStr")]
    pub total_fees_usd_str: String,
    /// `buyCount` plus `sellCount`.
    #[serde(rename = "tradeCount")]
    pub trade_count: i64,
    /// Distinct tokens bought in the period. Buying the same token again does not add to it.
    #[serde(rename = "uniqueTokensBought")]
    pub unique_tokens_bought: i64,
    /// Win rate in percentage points over decided token positions in the selected window. The unit is a token, not a swap: a token position is a win when its net PnL is positive, a loss when negative, and break-even tokens are excluded from the denominator entirely (`winRatePct = wins / (wins + losses)`).
    #[serde(rename = "winRatePct")]
    #[serde(with = "crate::core::number_serializers")]
    pub win_rate_pct: f64,
}

impl TraderPnlStats {
    pub fn builder() -> TraderPnlStatsBuilder {
        <TraderPnlStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderPnlStatsBuilder {
    buy_count: Option<i64>,
    pnl_usd: Option<f64>,
    pnl_usd_str: Option<String>,
    sell_count: Option<i64>,
    total_cost_usd: Option<f64>,
    total_cost_usd_str: Option<String>,
    total_fees_usd: Option<f64>,
    total_fees_usd_str: Option<String>,
    trade_count: Option<i64>,
    unique_tokens_bought: Option<i64>,
    win_rate_pct: Option<f64>,
}

impl TraderPnlStatsBuilder {
    pub fn buy_count(mut self, value: i64) -> Self {
        self.buy_count = Some(value);
        self
    }

    pub fn pnl_usd(mut self, value: f64) -> Self {
        self.pnl_usd = Some(value);
        self
    }

    pub fn pnl_usd_str(mut self, value: impl Into<String>) -> Self {
        self.pnl_usd_str = Some(value.into());
        self
    }

    pub fn sell_count(mut self, value: i64) -> Self {
        self.sell_count = Some(value);
        self
    }

    pub fn total_cost_usd(mut self, value: f64) -> Self {
        self.total_cost_usd = Some(value);
        self
    }

    pub fn total_cost_usd_str(mut self, value: impl Into<String>) -> Self {
        self.total_cost_usd_str = Some(value.into());
        self
    }

    pub fn total_fees_usd(mut self, value: f64) -> Self {
        self.total_fees_usd = Some(value);
        self
    }

    pub fn total_fees_usd_str(mut self, value: impl Into<String>) -> Self {
        self.total_fees_usd_str = Some(value.into());
        self
    }

    pub fn trade_count(mut self, value: i64) -> Self {
        self.trade_count = Some(value);
        self
    }

    pub fn unique_tokens_bought(mut self, value: i64) -> Self {
        self.unique_tokens_bought = Some(value);
        self
    }

    pub fn win_rate_pct(mut self, value: f64) -> Self {
        self.win_rate_pct = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderPnlStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_count`](TraderPnlStatsBuilder::buy_count)
    /// - [`pnl_usd`](TraderPnlStatsBuilder::pnl_usd)
    /// - [`pnl_usd_str`](TraderPnlStatsBuilder::pnl_usd_str)
    /// - [`sell_count`](TraderPnlStatsBuilder::sell_count)
    /// - [`total_cost_usd`](TraderPnlStatsBuilder::total_cost_usd)
    /// - [`total_cost_usd_str`](TraderPnlStatsBuilder::total_cost_usd_str)
    /// - [`total_fees_usd`](TraderPnlStatsBuilder::total_fees_usd)
    /// - [`total_fees_usd_str`](TraderPnlStatsBuilder::total_fees_usd_str)
    /// - [`trade_count`](TraderPnlStatsBuilder::trade_count)
    /// - [`unique_tokens_bought`](TraderPnlStatsBuilder::unique_tokens_bought)
    /// - [`win_rate_pct`](TraderPnlStatsBuilder::win_rate_pct)
    pub fn build(self) -> Result<TraderPnlStats, BuildError> {
        Ok(TraderPnlStats {
            buy_count: self
                .buy_count
                .ok_or_else(|| BuildError::missing_field("buy_count"))?,
            pnl_usd: self
                .pnl_usd
                .ok_or_else(|| BuildError::missing_field("pnl_usd"))?,
            pnl_usd_str: self
                .pnl_usd_str
                .ok_or_else(|| BuildError::missing_field("pnl_usd_str"))?,
            sell_count: self
                .sell_count
                .ok_or_else(|| BuildError::missing_field("sell_count"))?,
            total_cost_usd: self
                .total_cost_usd
                .ok_or_else(|| BuildError::missing_field("total_cost_usd"))?,
            total_cost_usd_str: self
                .total_cost_usd_str
                .ok_or_else(|| BuildError::missing_field("total_cost_usd_str"))?,
            total_fees_usd: self
                .total_fees_usd
                .ok_or_else(|| BuildError::missing_field("total_fees_usd"))?,
            total_fees_usd_str: self
                .total_fees_usd_str
                .ok_or_else(|| BuildError::missing_field("total_fees_usd_str"))?,
            trade_count: self
                .trade_count
                .ok_or_else(|| BuildError::missing_field("trade_count"))?,
            unique_tokens_bought: self
                .unique_tokens_bought
                .ok_or_else(|| BuildError::missing_field("unique_tokens_bought"))?,
            win_rate_pct: self
                .win_rate_pct
                .ok_or_else(|| BuildError::missing_field("win_rate_pct"))?,
        })
    }
}
