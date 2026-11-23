pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeTargetResponseConfigOne {
    #[serde(flatten)]
    pub trade_target_common_fields: TradeTargetCommon,
    /// Identifies a stop-loss target configuration. This value is always `STOP_LOSS`; the response includes `trigger`, `sellPct`, and `mode`.
    pub kind: TradeTargetResponseConfigOneKind,
    /// Stop-loss mode returned by the server. The value is always `NORMAL` or `TRAILING`, and this field is present in every stop-loss response.
    pub mode: TradeTargetResponseConfigOneMode,
}

impl TradeTargetResponseConfigOne {
    pub fn builder() -> TradeTargetResponseConfigOneBuilder {
        <TradeTargetResponseConfigOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeTargetResponseConfigOneBuilder {
    trade_target_common_fields: Option<TradeTargetCommon>,
    kind: Option<TradeTargetResponseConfigOneKind>,
    mode: Option<TradeTargetResponseConfigOneMode>,
}

impl TradeTargetResponseConfigOneBuilder {
    pub fn trade_target_common_fields(mut self, value: TradeTargetCommon) -> Self {
        self.trade_target_common_fields = Some(value);
        self
    }

    pub fn kind(mut self, value: TradeTargetResponseConfigOneKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn mode(mut self, value: TradeTargetResponseConfigOneMode) -> Self {
        self.mode = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeTargetResponseConfigOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_target_common_fields`](TradeTargetResponseConfigOneBuilder::trade_target_common_fields)
    /// - [`kind`](TradeTargetResponseConfigOneBuilder::kind)
    /// - [`mode`](TradeTargetResponseConfigOneBuilder::mode)
    pub fn build(self) -> Result<TradeTargetResponseConfigOne, BuildError> {
        Ok(TradeTargetResponseConfigOne {
            trade_target_common_fields: self
                .trade_target_common_fields
                .ok_or_else(|| BuildError::missing_field("trade_target_common_fields"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            mode: self.mode.ok_or_else(|| BuildError::missing_field("mode"))?,
        })
    }
}
