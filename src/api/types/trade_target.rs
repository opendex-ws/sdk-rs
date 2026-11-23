pub use crate::prelude::*;

/// A configured take-profit or stop-loss target with its trigger condition, sell percentage, identifier, and current status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeTarget {
    /// Identifier of the target, used as `{id}` when updating or removing it.
    pub id: String,
    /// `TAKE_PROFIT` triggers when the price rises; `STOP_LOSS` when it falls.
    pub kind: TradeTargetKind,
    /// `NORMAL` holds the trigger fixed; `TRAILING` follows the position's high-water mark. Stop-loss only, and defaults to `NORMAL`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<TradeTargetMode>,
    /// Share of the remaining tokens to sell when the target fires, above 0 and up to 100.
    #[serde(rename = "sellPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub sell_pct: f64,
    /// `LIVE` while the target can still fire; `MET` once it has.
    pub status: TradeTargetStatus,
    /// Condition that fires the target. A multiplier or percent change must point the way `kind` implies.
    pub trigger: TradeTargetTrigger,
}

impl TradeTarget {
    pub fn builder() -> TradeTargetBuilder {
        <TradeTargetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeTargetBuilder {
    id: Option<String>,
    kind: Option<TradeTargetKind>,
    mode: Option<TradeTargetMode>,
    sell_pct: Option<f64>,
    status: Option<TradeTargetStatus>,
    trigger: Option<TradeTargetTrigger>,
}

impl TradeTargetBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn kind(mut self, value: TradeTargetKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn mode(mut self, value: TradeTargetMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn sell_pct(mut self, value: f64) -> Self {
        self.sell_pct = Some(value);
        self
    }

    pub fn status(mut self, value: TradeTargetStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn trigger(mut self, value: TradeTargetTrigger) -> Self {
        self.trigger = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeTarget`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](TradeTargetBuilder::id)
    /// - [`kind`](TradeTargetBuilder::kind)
    /// - [`sell_pct`](TradeTargetBuilder::sell_pct)
    /// - [`status`](TradeTargetBuilder::status)
    /// - [`trigger`](TradeTargetBuilder::trigger)
    pub fn build(self) -> Result<TradeTarget, BuildError> {
        Ok(TradeTarget {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            mode: self.mode,
            sell_pct: self
                .sell_pct
                .ok_or_else(|| BuildError::missing_field("sell_pct"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            trigger: self
                .trigger
                .ok_or_else(|| BuildError::missing_field("trigger"))?,
        })
    }
}
