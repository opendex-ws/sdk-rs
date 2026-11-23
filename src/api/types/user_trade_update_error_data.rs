pub use crate::prelude::*;

/// Payload for a USER_TRADE_UPDATE_ERROR WebSocket event describing why a trade update failed.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserTradeUpdateErrorData {
    /// What went wrong, and which side and swaps it affected.
    pub detail: TradeUpdateErrorDetail,
}

impl UserTradeUpdateErrorData {
    pub fn builder() -> UserTradeUpdateErrorDataBuilder {
        <UserTradeUpdateErrorDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserTradeUpdateErrorDataBuilder {
    detail: Option<TradeUpdateErrorDetail>,
}

impl UserTradeUpdateErrorDataBuilder {
    pub fn detail(mut self, value: TradeUpdateErrorDetail) -> Self {
        self.detail = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserTradeUpdateErrorData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](UserTradeUpdateErrorDataBuilder::detail)
    pub fn build(self) -> Result<UserTradeUpdateErrorData, BuildError> {
        Ok(UserTradeUpdateErrorData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
        })
    }
}
