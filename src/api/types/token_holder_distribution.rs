pub use crate::prelude::*;

/// Token-holder concentration metrics for tracked categories, plus the number of insider wallets still holding the token.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenHolderDistribution {
    /// Share of supply held by bundler wallets. Unavailable data reports 0.
    #[serde(rename = "bundlerPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub bundler_pct: f64,
    /// Share of supply held by developer wallets. Unavailable data reports 0.
    #[serde(rename = "devPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub dev_pct: f64,
    /// Number of insider wallets still holding the token. Unavailable data reports 0.
    #[serde(rename = "insiderCount")]
    pub insider_count: i64,
    /// Share of supply held by insider wallets. Unavailable data reports 0.
    #[serde(rename = "insiderPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub insider_pct: f64,
    /// Share of supply left over once every tracked category is subtracted from 100%.
    #[serde(rename = "othersPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub others_pct: f64,
    /// Share of supply held by sniper wallets. Unavailable data reports 0.
    #[serde(rename = "sniperPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub sniper_pct: f64,
    /// Share of supply held by the ten largest holders. Unavailable data reports 0.
    #[serde(rename = "top10Pct")]
    #[serde(with = "crate::core::number_serializers")]
    pub top10pct: f64,
    /// Share of supply held by trader wallets. Unavailable data reports 0.
    #[serde(rename = "traderPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub trader_pct: f64,
}

impl TokenHolderDistribution {
    pub fn builder() -> TokenHolderDistributionBuilder {
        <TokenHolderDistributionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenHolderDistributionBuilder {
    bundler_pct: Option<f64>,
    dev_pct: Option<f64>,
    insider_count: Option<i64>,
    insider_pct: Option<f64>,
    others_pct: Option<f64>,
    sniper_pct: Option<f64>,
    top10pct: Option<f64>,
    trader_pct: Option<f64>,
}

impl TokenHolderDistributionBuilder {
    pub fn bundler_pct(mut self, value: f64) -> Self {
        self.bundler_pct = Some(value);
        self
    }

    pub fn dev_pct(mut self, value: f64) -> Self {
        self.dev_pct = Some(value);
        self
    }

    pub fn insider_count(mut self, value: i64) -> Self {
        self.insider_count = Some(value);
        self
    }

    pub fn insider_pct(mut self, value: f64) -> Self {
        self.insider_pct = Some(value);
        self
    }

    pub fn others_pct(mut self, value: f64) -> Self {
        self.others_pct = Some(value);
        self
    }

    pub fn sniper_pct(mut self, value: f64) -> Self {
        self.sniper_pct = Some(value);
        self
    }

    pub fn top10pct(mut self, value: f64) -> Self {
        self.top10pct = Some(value);
        self
    }

    pub fn trader_pct(mut self, value: f64) -> Self {
        self.trader_pct = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenHolderDistribution`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bundler_pct`](TokenHolderDistributionBuilder::bundler_pct)
    /// - [`dev_pct`](TokenHolderDistributionBuilder::dev_pct)
    /// - [`insider_count`](TokenHolderDistributionBuilder::insider_count)
    /// - [`insider_pct`](TokenHolderDistributionBuilder::insider_pct)
    /// - [`others_pct`](TokenHolderDistributionBuilder::others_pct)
    /// - [`sniper_pct`](TokenHolderDistributionBuilder::sniper_pct)
    /// - [`top10pct`](TokenHolderDistributionBuilder::top10pct)
    /// - [`trader_pct`](TokenHolderDistributionBuilder::trader_pct)
    pub fn build(self) -> Result<TokenHolderDistribution, BuildError> {
        Ok(TokenHolderDistribution {
            bundler_pct: self
                .bundler_pct
                .ok_or_else(|| BuildError::missing_field("bundler_pct"))?,
            dev_pct: self
                .dev_pct
                .ok_or_else(|| BuildError::missing_field("dev_pct"))?,
            insider_count: self
                .insider_count
                .ok_or_else(|| BuildError::missing_field("insider_count"))?,
            insider_pct: self
                .insider_pct
                .ok_or_else(|| BuildError::missing_field("insider_pct"))?,
            others_pct: self
                .others_pct
                .ok_or_else(|| BuildError::missing_field("others_pct"))?,
            sniper_pct: self
                .sniper_pct
                .ok_or_else(|| BuildError::missing_field("sniper_pct"))?,
            top10pct: self
                .top10pct
                .ok_or_else(|| BuildError::missing_field("top10pct"))?,
            trader_pct: self
                .trader_pct
                .ok_or_else(|| BuildError::missing_field("trader_pct"))?,
        })
    }
}
