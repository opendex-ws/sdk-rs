pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeTargetResponseConfigZero {
    #[serde(flatten)]
    pub trade_target_common_fields: TradeTargetCommon,
    /// Identifies a take-profit target configuration. This value is always `TAKE_PROFIT`; the configuration includes `trigger` and `sellPct` and has no `mode`.
    pub kind: TradeTargetResponseConfigZeroKind,
}

impl TradeTargetResponseConfigZero {
    pub fn builder() -> TradeTargetResponseConfigZeroBuilder {
        <TradeTargetResponseConfigZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeTargetResponseConfigZeroBuilder {
    trade_target_common_fields: Option<TradeTargetCommon>,
    kind: Option<TradeTargetResponseConfigZeroKind>,
}

impl TradeTargetResponseConfigZeroBuilder {
    pub fn trade_target_common_fields(mut self, value: TradeTargetCommon) -> Self {
        self.trade_target_common_fields = Some(value);
        self
    }

    pub fn kind(mut self, value: TradeTargetResponseConfigZeroKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeTargetResponseConfigZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_target_common_fields`](TradeTargetResponseConfigZeroBuilder::trade_target_common_fields)
    /// - [`kind`](TradeTargetResponseConfigZeroBuilder::kind)
    pub fn build(self) -> Result<TradeTargetResponseConfigZero, BuildError> {
        Ok(TradeTargetResponseConfigZero {
            trade_target_common_fields: self
                .trade_target_common_fields
                .ok_or_else(|| BuildError::missing_field("trade_target_common_fields"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
