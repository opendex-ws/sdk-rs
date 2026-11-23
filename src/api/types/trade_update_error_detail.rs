pub use crate::prelude::*;

/// Details of a failed trade update, including the failure message and optional context about the affected trade side and swaps.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeUpdateErrorDetail {
    /// Message explaining why the update failed.
    pub error: String,
    /// Side the failure happened on, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<TradeSide>,
    /// Swaps involved in the failure, when any are known.
    #[serde(rename = "swapIds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_ids: Option<Vec<SwapId>>,
}

impl TradeUpdateErrorDetail {
    pub fn builder() -> TradeUpdateErrorDetailBuilder {
        <TradeUpdateErrorDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeUpdateErrorDetailBuilder {
    error: Option<String>,
    side: Option<TradeSide>,
    swap_ids: Option<Vec<SwapId>>,
}

impl TradeUpdateErrorDetailBuilder {
    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    pub fn side(mut self, value: TradeSide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn swap_ids(mut self, value: Vec<SwapId>) -> Self {
        self.swap_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeUpdateErrorDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`error`](TradeUpdateErrorDetailBuilder::error)
    pub fn build(self) -> Result<TradeUpdateErrorDetail, BuildError> {
        Ok(TradeUpdateErrorDetail {
            error: self
                .error
                .ok_or_else(|| BuildError::missing_field("error"))?,
            side: self.side,
            swap_ids: self.swap_ids,
        })
    }
}
