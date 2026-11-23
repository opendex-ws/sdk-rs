pub use crate::prelude::*;

/// A trade target that has been met, including its target configuration, the time it was reached, and the swaps associated with meeting it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeMetTarget {
    #[serde(flatten)]
    pub trade_target_fields: TradeTarget,
    /// When the target fired.
    #[serde(rename = "metAt")]
    pub met_at: ReadableTimestamp,
    /// Swaps created when this target fired. Find them in `swaps`.
    #[serde(rename = "swapIds")]
    pub swap_ids: Vec<i64>,
}

impl TradeMetTarget {
    pub fn builder() -> TradeMetTargetBuilder {
        <TradeMetTargetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeMetTargetBuilder {
    trade_target_fields: Option<TradeTarget>,
    met_at: Option<ReadableTimestamp>,
    swap_ids: Option<Vec<i64>>,
}

impl TradeMetTargetBuilder {
    pub fn trade_target_fields(mut self, value: TradeTarget) -> Self {
        self.trade_target_fields = Some(value);
        self
    }

    pub fn met_at(mut self, value: ReadableTimestamp) -> Self {
        self.met_at = Some(value);
        self
    }

    pub fn swap_ids(mut self, value: Vec<i64>) -> Self {
        self.swap_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeMetTarget`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_target_fields`](TradeMetTargetBuilder::trade_target_fields)
    /// - [`met_at`](TradeMetTargetBuilder::met_at)
    /// - [`swap_ids`](TradeMetTargetBuilder::swap_ids)
    pub fn build(self) -> Result<TradeMetTarget, BuildError> {
        Ok(TradeMetTarget {
            trade_target_fields: self
                .trade_target_fields
                .ok_or_else(|| BuildError::missing_field("trade_target_fields"))?,
            met_at: self
                .met_at
                .ok_or_else(|| BuildError::missing_field("met_at"))?,
            swap_ids: self
                .swap_ids
                .ok_or_else(|| BuildError::missing_field("swap_ids"))?,
        })
    }
}
