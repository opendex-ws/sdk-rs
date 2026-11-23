pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeTargetConfigZero {
    #[serde(flatten)]
    pub trade_target_common_fields: TradeTargetCommon,
    /// Selects the take-profit variant. The only accepted value is TAKE_PROFIT.
    pub kind: TradeTargetConfigZeroKind,
}

impl TradeTargetConfigZero {
    pub fn builder() -> TradeTargetConfigZeroBuilder {
        <TradeTargetConfigZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeTargetConfigZeroBuilder {
    trade_target_common_fields: Option<TradeTargetCommon>,
    kind: Option<TradeTargetConfigZeroKind>,
}

impl TradeTargetConfigZeroBuilder {
    pub fn trade_target_common_fields(mut self, value: TradeTargetCommon) -> Self {
        self.trade_target_common_fields = Some(value);
        self
    }

    pub fn kind(mut self, value: TradeTargetConfigZeroKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeTargetConfigZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_target_common_fields`](TradeTargetConfigZeroBuilder::trade_target_common_fields)
    /// - [`kind`](TradeTargetConfigZeroBuilder::kind)
    pub fn build(self) -> Result<TradeTargetConfigZero, BuildError> {
        Ok(TradeTargetConfigZero {
            trade_target_common_fields: self
                .trade_target_common_fields
                .ok_or_else(|| BuildError::missing_field("trade_target_common_fields"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
