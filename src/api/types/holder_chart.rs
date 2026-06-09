pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct HolderChart {
    #[serde(rename = "bundlerPct")]
    #[serde(default)]
    pub bundler_pct: StringEncodedDecimal,
    #[serde(rename = "devPct")]
    #[serde(default)]
    pub dev_pct: StringEncodedDecimal,
    #[serde(rename = "insiderCount")]
    #[serde(default)]
    pub insider_count: i64,
    #[serde(rename = "insiderPct")]
    #[serde(default)]
    pub insider_pct: StringEncodedDecimal,
    #[serde(rename = "othersPct")]
    #[serde(default)]
    pub others_pct: StringEncodedDecimal,
    #[serde(rename = "sniperPct")]
    #[serde(default)]
    pub sniper_pct: StringEncodedDecimal,
    #[serde(rename = "top10Pct")]
    #[serde(default)]
    pub top10pct: StringEncodedDecimal,
    #[serde(rename = "traderPct")]
    #[serde(default)]
    pub trader_pct: StringEncodedDecimal,
}

impl HolderChart {
    pub fn builder() -> HolderChartBuilder {
        <HolderChartBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HolderChartBuilder {
    bundler_pct: Option<StringEncodedDecimal>,
    dev_pct: Option<StringEncodedDecimal>,
    insider_count: Option<i64>,
    insider_pct: Option<StringEncodedDecimal>,
    others_pct: Option<StringEncodedDecimal>,
    sniper_pct: Option<StringEncodedDecimal>,
    top10pct: Option<StringEncodedDecimal>,
    trader_pct: Option<StringEncodedDecimal>,
}

impl HolderChartBuilder {
    pub fn bundler_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.bundler_pct = Some(value);
        self
    }

    pub fn dev_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.dev_pct = Some(value);
        self
    }

    pub fn insider_count(mut self, value: i64) -> Self {
        self.insider_count = Some(value);
        self
    }

    pub fn insider_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.insider_pct = Some(value);
        self
    }

    pub fn others_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.others_pct = Some(value);
        self
    }

    pub fn sniper_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.sniper_pct = Some(value);
        self
    }

    pub fn top10pct(mut self, value: StringEncodedDecimal) -> Self {
        self.top10pct = Some(value);
        self
    }

    pub fn trader_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.trader_pct = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`HolderChart`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bundler_pct`](HolderChartBuilder::bundler_pct)
    /// - [`dev_pct`](HolderChartBuilder::dev_pct)
    /// - [`insider_count`](HolderChartBuilder::insider_count)
    /// - [`insider_pct`](HolderChartBuilder::insider_pct)
    /// - [`others_pct`](HolderChartBuilder::others_pct)
    /// - [`sniper_pct`](HolderChartBuilder::sniper_pct)
    /// - [`top10pct`](HolderChartBuilder::top10pct)
    /// - [`trader_pct`](HolderChartBuilder::trader_pct)
    pub fn build(self) -> Result<HolderChart, BuildError> {
        Ok(HolderChart {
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
