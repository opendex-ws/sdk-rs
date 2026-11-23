pub use crate::prelude::*;

/// Historical target configuration captured for a swap triggered by this target, including its UUID, kind, trigger condition, stop-loss mode when applicable, and the percentage of remaining tokens sold.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeSwapTargetSnapshot {
    /// `TAKE_PROFIT` triggers when the price rises; `STOP_LOSS` when it falls.
    pub kind: TradeSwapTargetSnapshotKind,
    /// `NORMAL` or `TRAILING`. Stop-loss only, and defaults to `NORMAL`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<TradeSwapTargetSnapshotMode>,
    /// Share of the remaining tokens sold when the target fired.
    #[serde(rename = "sellPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub sell_pct: f64,
    /// UUID of the target that fired.
    #[serde(rename = "targetId")]
    pub target_id: String,
    /// Condition that fired the target.
    pub trigger: TradeTargetTrigger,
}

impl TradeSwapTargetSnapshot {
    pub fn builder() -> TradeSwapTargetSnapshotBuilder {
        <TradeSwapTargetSnapshotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeSwapTargetSnapshotBuilder {
    kind: Option<TradeSwapTargetSnapshotKind>,
    mode: Option<TradeSwapTargetSnapshotMode>,
    sell_pct: Option<f64>,
    target_id: Option<String>,
    trigger: Option<TradeTargetTrigger>,
}

impl TradeSwapTargetSnapshotBuilder {
    pub fn kind(mut self, value: TradeSwapTargetSnapshotKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn mode(mut self, value: TradeSwapTargetSnapshotMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn sell_pct(mut self, value: f64) -> Self {
        self.sell_pct = Some(value);
        self
    }

    pub fn target_id(mut self, value: impl Into<String>) -> Self {
        self.target_id = Some(value.into());
        self
    }

    pub fn trigger(mut self, value: TradeTargetTrigger) -> Self {
        self.trigger = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeSwapTargetSnapshot`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](TradeSwapTargetSnapshotBuilder::kind)
    /// - [`sell_pct`](TradeSwapTargetSnapshotBuilder::sell_pct)
    /// - [`target_id`](TradeSwapTargetSnapshotBuilder::target_id)
    /// - [`trigger`](TradeSwapTargetSnapshotBuilder::trigger)
    pub fn build(self) -> Result<TradeSwapTargetSnapshot, BuildError> {
        Ok(TradeSwapTargetSnapshot {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            mode: self.mode,
            sell_pct: self
                .sell_pct
                .ok_or_else(|| BuildError::missing_field("sell_pct"))?,
            target_id: self
                .target_id
                .ok_or_else(|| BuildError::missing_field("target_id"))?,
            trigger: self
                .trigger
                .ok_or_else(|| BuildError::missing_field("trigger"))?,
        })
    }
}
