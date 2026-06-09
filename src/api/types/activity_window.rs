pub use crate::prelude::*;

/// Trading activity metrics for a specific time window.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ActivityWindow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buys: Option<RangeFilterU64>,
    #[serde(rename = "priceChangePercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_change_percent: Option<RangeFilterF32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sells: Option<RangeFilterU64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<RangeFilterU64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<RangeFilterF32>,
}

impl ActivityWindow {
    pub fn builder() -> ActivityWindowBuilder {
        <ActivityWindowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ActivityWindowBuilder {
    buys: Option<RangeFilterU64>,
    price_change_percent: Option<RangeFilterF32>,
    sells: Option<RangeFilterU64>,
    transactions: Option<RangeFilterU64>,
    volume: Option<RangeFilterF32>,
}

impl ActivityWindowBuilder {
    pub fn buys(mut self, value: RangeFilterU64) -> Self {
        self.buys = Some(value);
        self
    }

    pub fn price_change_percent(mut self, value: RangeFilterF32) -> Self {
        self.price_change_percent = Some(value);
        self
    }

    pub fn sells(mut self, value: RangeFilterU64) -> Self {
        self.sells = Some(value);
        self
    }

    pub fn transactions(mut self, value: RangeFilterU64) -> Self {
        self.transactions = Some(value);
        self
    }

    pub fn volume(mut self, value: RangeFilterF32) -> Self {
        self.volume = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ActivityWindow`].
    pub fn build(self) -> Result<ActivityWindow, BuildError> {
        Ok(ActivityWindow {
            buys: self.buys,
            price_change_percent: self.price_change_percent,
            sells: self.sells,
            transactions: self.transactions,
            volume: self.volume,
        })
    }
}
