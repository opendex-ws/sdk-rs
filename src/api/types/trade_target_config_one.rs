pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeTargetConfigOne {
    #[serde(flatten)]
    pub trade_target_common_fields: TradeTargetCommon,
    /// Selects the stop-loss variant. The only accepted value is STOP_LOSS.
    pub kind: TradeTargetConfigOneKind,
    /// Optional stop-loss mode. Use NORMAL or TRAILING; when omitted, it defaults to NORMAL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<TradeTargetConfigOneMode>,
}

impl TradeTargetConfigOne {
    pub fn builder() -> TradeTargetConfigOneBuilder {
        <TradeTargetConfigOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeTargetConfigOneBuilder {
    trade_target_common_fields: Option<TradeTargetCommon>,
    kind: Option<TradeTargetConfigOneKind>,
    mode: Option<TradeTargetConfigOneMode>,
}

impl TradeTargetConfigOneBuilder {
    pub fn trade_target_common_fields(mut self, value: TradeTargetCommon) -> Self {
        self.trade_target_common_fields = Some(value);
        self
    }

    pub fn kind(mut self, value: TradeTargetConfigOneKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn mode(mut self, value: TradeTargetConfigOneMode) -> Self {
        self.mode = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeTargetConfigOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_target_common_fields`](TradeTargetConfigOneBuilder::trade_target_common_fields)
    /// - [`kind`](TradeTargetConfigOneBuilder::kind)
    pub fn build(self) -> Result<TradeTargetConfigOne, BuildError> {
        Ok(TradeTargetConfigOne {
            trade_target_common_fields: self
                .trade_target_common_fields
                .ok_or_else(|| BuildError::missing_field("trade_target_common_fields"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            mode: self.mode,
        })
    }
}
