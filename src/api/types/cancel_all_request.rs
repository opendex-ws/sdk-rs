pub use crate::prelude::*;

/// Cancels a trade by id: aborts every currently pending or submitted swap on the trade, then removes the trade from the engine.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct CancelAllRequest {
    /// The trade to cancel. Take the id from the active trade list.
    pub trade_id: TradeId,
}

impl CancelAllRequest {
    pub fn builder() -> CancelAllRequestBuilder {
        <CancelAllRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CancelAllRequestBuilder {
    trade_id: Option<TradeId>,
}

impl CancelAllRequestBuilder {
    pub fn trade_id(mut self, value: TradeId) -> Self {
        self.trade_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CancelAllRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_id`](CancelAllRequestBuilder::trade_id)
    pub fn build(self) -> Result<CancelAllRequest, BuildError> {
        Ok(CancelAllRequest {
            trade_id: self
                .trade_id
                .ok_or_else(|| BuildError::missing_field("trade_id"))?,
        })
    }
}
