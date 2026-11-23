pub use crate::prelude::*;

/// Aggregated statistics for a user's closed trades on one chain.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UserChainStats {
    /// Total spent buying, across closed trades on this chain.
    #[serde(rename = "boughtUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub bought_usd: f64,
    /// Exact decimal string for `boughtUsd`.
    #[serde(rename = "boughtUsdStr")]
    pub bought_usd_str: String,
    /// Number of losing closed trades on this chain.
    pub losses: i64,
    /// Total received minus total spent, across closed trades on this chain.
    #[serde(rename = "profitUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub profit_usd: f64,
    /// Exact decimal string for `profitUsd`.
    #[serde(rename = "profitUsdStr")]
    pub profit_usd_str: String,
    /// Total received selling, across closed trades on this chain.
    #[serde(rename = "soldUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub sold_usd: f64,
    /// Exact decimal string for `soldUsd`.
    #[serde(rename = "soldUsdStr")]
    pub sold_usd_str: String,
    /// Number of closed trades on this chain.
    pub trades: i64,
    /// Number of winning closed trades on this chain.
    pub wins: i64,
}

impl UserChainStats {
    pub fn builder() -> UserChainStatsBuilder {
        <UserChainStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserChainStatsBuilder {
    bought_usd: Option<f64>,
    bought_usd_str: Option<String>,
    losses: Option<i64>,
    profit_usd: Option<f64>,
    profit_usd_str: Option<String>,
    sold_usd: Option<f64>,
    sold_usd_str: Option<String>,
    trades: Option<i64>,
    wins: Option<i64>,
}

impl UserChainStatsBuilder {
    pub fn bought_usd(mut self, value: f64) -> Self {
        self.bought_usd = Some(value);
        self
    }

    pub fn bought_usd_str(mut self, value: impl Into<String>) -> Self {
        self.bought_usd_str = Some(value.into());
        self
    }

    pub fn losses(mut self, value: i64) -> Self {
        self.losses = Some(value);
        self
    }

    pub fn profit_usd(mut self, value: f64) -> Self {
        self.profit_usd = Some(value);
        self
    }

    pub fn profit_usd_str(mut self, value: impl Into<String>) -> Self {
        self.profit_usd_str = Some(value.into());
        self
    }

    pub fn sold_usd(mut self, value: f64) -> Self {
        self.sold_usd = Some(value);
        self
    }

    pub fn sold_usd_str(mut self, value: impl Into<String>) -> Self {
        self.sold_usd_str = Some(value.into());
        self
    }

    pub fn trades(mut self, value: i64) -> Self {
        self.trades = Some(value);
        self
    }

    pub fn wins(mut self, value: i64) -> Self {
        self.wins = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserChainStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bought_usd`](UserChainStatsBuilder::bought_usd)
    /// - [`bought_usd_str`](UserChainStatsBuilder::bought_usd_str)
    /// - [`losses`](UserChainStatsBuilder::losses)
    /// - [`profit_usd`](UserChainStatsBuilder::profit_usd)
    /// - [`profit_usd_str`](UserChainStatsBuilder::profit_usd_str)
    /// - [`sold_usd`](UserChainStatsBuilder::sold_usd)
    /// - [`sold_usd_str`](UserChainStatsBuilder::sold_usd_str)
    /// - [`trades`](UserChainStatsBuilder::trades)
    /// - [`wins`](UserChainStatsBuilder::wins)
    pub fn build(self) -> Result<UserChainStats, BuildError> {
        Ok(UserChainStats {
            bought_usd: self
                .bought_usd
                .ok_or_else(|| BuildError::missing_field("bought_usd"))?,
            bought_usd_str: self
                .bought_usd_str
                .ok_or_else(|| BuildError::missing_field("bought_usd_str"))?,
            losses: self
                .losses
                .ok_or_else(|| BuildError::missing_field("losses"))?,
            profit_usd: self
                .profit_usd
                .ok_or_else(|| BuildError::missing_field("profit_usd"))?,
            profit_usd_str: self
                .profit_usd_str
                .ok_or_else(|| BuildError::missing_field("profit_usd_str"))?,
            sold_usd: self
                .sold_usd
                .ok_or_else(|| BuildError::missing_field("sold_usd"))?,
            sold_usd_str: self
                .sold_usd_str
                .ok_or_else(|| BuildError::missing_field("sold_usd_str"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
            wins: self.wins.ok_or_else(|| BuildError::missing_field("wins"))?,
        })
    }
}
