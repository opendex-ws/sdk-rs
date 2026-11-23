pub use crate::prelude::*;

/// Configuration for a sell target, including the condition that triggers it and the percentage of remaining tokens to sell.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeTargetCommon {
    /// Share of the remaining tokens to sell when the target fires, above 0 and up to 100.
    #[serde(rename = "sellPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub sell_pct: f64,
    /// Condition that fires the target. A multiplier or percent change must point the way `kind` implies.
    pub trigger: TradeTargetTrigger,
}

impl TradeTargetCommon {
    pub fn builder() -> TradeTargetCommonBuilder {
        <TradeTargetCommonBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeTargetCommonBuilder {
    sell_pct: Option<f64>,
    trigger: Option<TradeTargetTrigger>,
}

impl TradeTargetCommonBuilder {
    pub fn sell_pct(mut self, value: f64) -> Self {
        self.sell_pct = Some(value);
        self
    }

    pub fn trigger(mut self, value: TradeTargetTrigger) -> Self {
        self.trigger = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeTargetCommon`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sell_pct`](TradeTargetCommonBuilder::sell_pct)
    /// - [`trigger`](TradeTargetCommonBuilder::trigger)
    pub fn build(self) -> Result<TradeTargetCommon, BuildError> {
        Ok(TradeTargetCommon {
            sell_pct: self
                .sell_pct
                .ok_or_else(|| BuildError::missing_field("sell_pct"))?,
            trigger: self
                .trigger
                .ok_or_else(|| BuildError::missing_field("trigger"))?,
        })
    }
}
