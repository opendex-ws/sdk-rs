pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PendingSellOriginOne {
    pub trigger: PendingTradeSwapTrigger,
    pub r#type: PendingSellOriginOneType,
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
}

impl PendingSellOriginOne {
    pub fn builder() -> PendingSellOriginOneBuilder {
        <PendingSellOriginOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PendingSellOriginOneBuilder {
    trigger: Option<PendingTradeSwapTrigger>,
    r#type: Option<PendingSellOriginOneType>,
    kind: Option<TradeSwapTargetSnapshotKind>,
    mode: Option<TradeSwapTargetSnapshotMode>,
    sell_pct: Option<f64>,
    target_id: Option<String>,
}

impl PendingSellOriginOneBuilder {
    pub fn trigger(mut self, value: PendingTradeSwapTrigger) -> Self {
        self.trigger = Some(value);
        self
    }

    pub fn r#type(mut self, value: PendingSellOriginOneType) -> Self {
        self.r#type = Some(value);
        self
    }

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

    /// Consumes the builder and constructs a [`PendingSellOriginOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trigger`](PendingSellOriginOneBuilder::trigger)
    /// - [`r#type`](PendingSellOriginOneBuilder::r#type)
    /// - [`kind`](PendingSellOriginOneBuilder::kind)
    /// - [`sell_pct`](PendingSellOriginOneBuilder::sell_pct)
    /// - [`target_id`](PendingSellOriginOneBuilder::target_id)
    pub fn build(self) -> Result<PendingSellOriginOne, BuildError> {
        Ok(PendingSellOriginOne {
            trigger: self
                .trigger
                .ok_or_else(|| BuildError::missing_field("trigger"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            mode: self.mode,
            sell_pct: self
                .sell_pct
                .ok_or_else(|| BuildError::missing_field("sell_pct"))?,
            target_id: self
                .target_id
                .ok_or_else(|| BuildError::missing_field("target_id"))?,
        })
    }
}
