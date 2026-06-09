pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ChainTradeStats {
    pub chain: SupportedChainName,
    #[serde(default)]
    pub losses: i64,
    #[serde(rename = "totalCostUsd")]
    #[serde(default)]
    pub total_cost_usd: StringEncodedDecimal,
    #[serde(rename = "totalReturnUsd")]
    #[serde(default)]
    pub total_return_usd: StringEncodedDecimal,
    #[serde(rename = "totalRevenueUsd")]
    #[serde(default)]
    pub total_revenue_usd: StringEncodedDecimal,
    #[serde(rename = "totalTrades")]
    #[serde(default)]
    pub total_trades: i64,
    #[serde(default)]
    pub wins: i64,
}

impl ChainTradeStats {
    pub fn builder() -> ChainTradeStatsBuilder {
        <ChainTradeStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChainTradeStatsBuilder {
    chain: Option<SupportedChainName>,
    losses: Option<i64>,
    total_cost_usd: Option<StringEncodedDecimal>,
    total_return_usd: Option<StringEncodedDecimal>,
    total_revenue_usd: Option<StringEncodedDecimal>,
    total_trades: Option<i64>,
    wins: Option<i64>,
}

impl ChainTradeStatsBuilder {
    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn losses(mut self, value: i64) -> Self {
        self.losses = Some(value);
        self
    }

    pub fn total_cost_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.total_cost_usd = Some(value);
        self
    }

    pub fn total_return_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.total_return_usd = Some(value);
        self
    }

    pub fn total_revenue_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.total_revenue_usd = Some(value);
        self
    }

    pub fn total_trades(mut self, value: i64) -> Self {
        self.total_trades = Some(value);
        self
    }

    pub fn wins(mut self, value: i64) -> Self {
        self.wins = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChainTradeStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](ChainTradeStatsBuilder::chain)
    /// - [`losses`](ChainTradeStatsBuilder::losses)
    /// - [`total_cost_usd`](ChainTradeStatsBuilder::total_cost_usd)
    /// - [`total_return_usd`](ChainTradeStatsBuilder::total_return_usd)
    /// - [`total_revenue_usd`](ChainTradeStatsBuilder::total_revenue_usd)
    /// - [`total_trades`](ChainTradeStatsBuilder::total_trades)
    /// - [`wins`](ChainTradeStatsBuilder::wins)
    pub fn build(self) -> Result<ChainTradeStats, BuildError> {
        Ok(ChainTradeStats {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            losses: self
                .losses
                .ok_or_else(|| BuildError::missing_field("losses"))?,
            total_cost_usd: self
                .total_cost_usd
                .ok_or_else(|| BuildError::missing_field("total_cost_usd"))?,
            total_return_usd: self
                .total_return_usd
                .ok_or_else(|| BuildError::missing_field("total_return_usd"))?,
            total_revenue_usd: self
                .total_revenue_usd
                .ok_or_else(|| BuildError::missing_field("total_revenue_usd"))?,
            total_trades: self
                .total_trades
                .ok_or_else(|| BuildError::missing_field("total_trades"))?,
            wins: self.wins.ok_or_else(|| BuildError::missing_field("wins"))?,
        })
    }
}
