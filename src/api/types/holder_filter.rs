pub use crate::prelude::*;

/// Filter tokens by holder composition. Counts are absolute numbers, ratios are decimals (0.0 = 0%, 1.0 = 100%).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct HolderFilter {
    #[serde(rename = "bundlerHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundler_holding_pct: Option<RangeFilterF32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundlers: Option<RangeFilterU64>,
    #[serde(rename = "devHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_holding_pct: Option<RangeFilterF32>,
    #[serde(rename = "insiderHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insider_holding_pct: Option<RangeFilterF32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insiders: Option<RangeFilterU64>,
    #[serde(rename = "sniperHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sniper_holding_pct: Option<RangeFilterF32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snipers: Option<RangeFilterU64>,
    #[serde(rename = "top10HoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top10holding_pct: Option<RangeFilterF32>,
    #[serde(rename = "traderHoldingPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trader_holding_pct: Option<RangeFilterF32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traders: Option<RangeFilterU64>,
}

impl HolderFilter {
    pub fn builder() -> HolderFilterBuilder {
        <HolderFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HolderFilterBuilder {
    bundler_holding_pct: Option<RangeFilterF32>,
    bundlers: Option<RangeFilterU64>,
    dev_holding_pct: Option<RangeFilterF32>,
    insider_holding_pct: Option<RangeFilterF32>,
    insiders: Option<RangeFilterU64>,
    sniper_holding_pct: Option<RangeFilterF32>,
    snipers: Option<RangeFilterU64>,
    top10holding_pct: Option<RangeFilterF32>,
    trader_holding_pct: Option<RangeFilterF32>,
    traders: Option<RangeFilterU64>,
}

impl HolderFilterBuilder {
    pub fn bundler_holding_pct(mut self, value: RangeFilterF32) -> Self {
        self.bundler_holding_pct = Some(value);
        self
    }

    pub fn bundlers(mut self, value: RangeFilterU64) -> Self {
        self.bundlers = Some(value);
        self
    }

    pub fn dev_holding_pct(mut self, value: RangeFilterF32) -> Self {
        self.dev_holding_pct = Some(value);
        self
    }

    pub fn insider_holding_pct(mut self, value: RangeFilterF32) -> Self {
        self.insider_holding_pct = Some(value);
        self
    }

    pub fn insiders(mut self, value: RangeFilterU64) -> Self {
        self.insiders = Some(value);
        self
    }

    pub fn sniper_holding_pct(mut self, value: RangeFilterF32) -> Self {
        self.sniper_holding_pct = Some(value);
        self
    }

    pub fn snipers(mut self, value: RangeFilterU64) -> Self {
        self.snipers = Some(value);
        self
    }

    pub fn top10holding_pct(mut self, value: RangeFilterF32) -> Self {
        self.top10holding_pct = Some(value);
        self
    }

    pub fn trader_holding_pct(mut self, value: RangeFilterF32) -> Self {
        self.trader_holding_pct = Some(value);
        self
    }

    pub fn traders(mut self, value: RangeFilterU64) -> Self {
        self.traders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`HolderFilter`].
    pub fn build(self) -> Result<HolderFilter, BuildError> {
        Ok(HolderFilter {
            bundler_holding_pct: self.bundler_holding_pct,
            bundlers: self.bundlers,
            dev_holding_pct: self.dev_holding_pct,
            insider_holding_pct: self.insider_holding_pct,
            insiders: self.insiders,
            sniper_holding_pct: self.sniper_holding_pct,
            snipers: self.snipers,
            top10holding_pct: self.top10holding_pct,
            trader_holding_pct: self.trader_holding_pct,
            traders: self.traders,
        })
    }
}
