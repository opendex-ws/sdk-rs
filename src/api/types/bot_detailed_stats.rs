pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotDetailedStats {
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub bought: f64,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub fees: f64,
    #[serde(default)]
    pub losses: i64,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub profit: f64,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub sold: f64,
    #[serde(rename = "timesBought")]
    #[serde(default)]
    pub times_bought: i64,
    #[serde(default)]
    pub wins: i64,
}

impl BotDetailedStats {
    pub fn builder() -> BotDetailedStatsBuilder {
        <BotDetailedStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotDetailedStatsBuilder {
    bought: Option<f64>,
    fees: Option<f64>,
    losses: Option<i64>,
    profit: Option<f64>,
    sold: Option<f64>,
    times_bought: Option<i64>,
    wins: Option<i64>,
}

impl BotDetailedStatsBuilder {
    pub fn bought(mut self, value: f64) -> Self {
        self.bought = Some(value);
        self
    }

    pub fn fees(mut self, value: f64) -> Self {
        self.fees = Some(value);
        self
    }

    pub fn losses(mut self, value: i64) -> Self {
        self.losses = Some(value);
        self
    }

    pub fn profit(mut self, value: f64) -> Self {
        self.profit = Some(value);
        self
    }

    pub fn sold(mut self, value: f64) -> Self {
        self.sold = Some(value);
        self
    }

    pub fn times_bought(mut self, value: i64) -> Self {
        self.times_bought = Some(value);
        self
    }

    pub fn wins(mut self, value: i64) -> Self {
        self.wins = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotDetailedStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bought`](BotDetailedStatsBuilder::bought)
    /// - [`fees`](BotDetailedStatsBuilder::fees)
    /// - [`losses`](BotDetailedStatsBuilder::losses)
    /// - [`profit`](BotDetailedStatsBuilder::profit)
    /// - [`sold`](BotDetailedStatsBuilder::sold)
    /// - [`times_bought`](BotDetailedStatsBuilder::times_bought)
    /// - [`wins`](BotDetailedStatsBuilder::wins)
    pub fn build(self) -> Result<BotDetailedStats, BuildError> {
        Ok(BotDetailedStats {
            bought: self
                .bought
                .ok_or_else(|| BuildError::missing_field("bought"))?,
            fees: self.fees.ok_or_else(|| BuildError::missing_field("fees"))?,
            losses: self
                .losses
                .ok_or_else(|| BuildError::missing_field("losses"))?,
            profit: self
                .profit
                .ok_or_else(|| BuildError::missing_field("profit"))?,
            sold: self.sold.ok_or_else(|| BuildError::missing_field("sold"))?,
            times_bought: self
                .times_bought
                .ok_or_else(|| BuildError::missing_field("times_bought"))?,
            wins: self.wins.ok_or_else(|| BuildError::missing_field("wins"))?,
        })
    }
}
