pub use crate::prelude::*;

/// Aggregate performance statistics for the bots included in the page response. Monetary values are in USD, and count values are non-negative integers.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotStats {
    /// Total USD value spent on purchases.
    #[serde(rename = "boughtUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub bought_usd: f64,
    /// Total trading fees paid in USD.
    #[serde(rename = "feesUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub fees_usd: f64,
    /// Closed trades that sold for no more than they cost. Fees are not counted, so a break-even trade is a loss.
    pub losses: i64,
    /// Sold value minus bought value, in USD. Fees are not subtracted.
    #[serde(rename = "profitUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub profit_usd: f64,
    /// Total USD value received from sales.
    #[serde(rename = "soldUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub sold_usd: f64,
    /// Trades opened, open and closed. Only closed ones count as a win or a loss.
    pub trades: i64,
    /// Closed trades that sold for more than they cost. Fees are not counted.
    pub wins: i64,
}

impl BotStats {
    pub fn builder() -> BotStatsBuilder {
        <BotStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotStatsBuilder {
    bought_usd: Option<f64>,
    fees_usd: Option<f64>,
    losses: Option<i64>,
    profit_usd: Option<f64>,
    sold_usd: Option<f64>,
    trades: Option<i64>,
    wins: Option<i64>,
}

impl BotStatsBuilder {
    pub fn bought_usd(mut self, value: f64) -> Self {
        self.bought_usd = Some(value);
        self
    }

    pub fn fees_usd(mut self, value: f64) -> Self {
        self.fees_usd = Some(value);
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

    pub fn sold_usd(mut self, value: f64) -> Self {
        self.sold_usd = Some(value);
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

    /// Consumes the builder and constructs a [`BotStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bought_usd`](BotStatsBuilder::bought_usd)
    /// - [`fees_usd`](BotStatsBuilder::fees_usd)
    /// - [`losses`](BotStatsBuilder::losses)
    /// - [`profit_usd`](BotStatsBuilder::profit_usd)
    /// - [`sold_usd`](BotStatsBuilder::sold_usd)
    /// - [`trades`](BotStatsBuilder::trades)
    /// - [`wins`](BotStatsBuilder::wins)
    pub fn build(self) -> Result<BotStats, BuildError> {
        Ok(BotStats {
            bought_usd: self
                .bought_usd
                .ok_or_else(|| BuildError::missing_field("bought_usd"))?,
            fees_usd: self
                .fees_usd
                .ok_or_else(|| BuildError::missing_field("fees_usd"))?,
            losses: self
                .losses
                .ok_or_else(|| BuildError::missing_field("losses"))?,
            profit_usd: self
                .profit_usd
                .ok_or_else(|| BuildError::missing_field("profit_usd"))?,
            sold_usd: self
                .sold_usd
                .ok_or_else(|| BuildError::missing_field("sold_usd"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
            wins: self.wins.ok_or_else(|| BuildError::missing_field("wins"))?,
        })
    }
}
