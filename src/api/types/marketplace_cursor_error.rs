pub use crate::prelude::*;

/// The catalog changed after this cursor was issued.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MarketplaceCursorError {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<MarketplaceCursorErrorCode>,
    /// Optional specific error code, such as `venue_wallets_preparing`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Human-readable explanation of the error. Match on `error` instead.
    pub message: String,
    /// When `true`, retry after the response's Retry-After delay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retryable: Option<bool>,
}

impl MarketplaceCursorError {
    pub fn builder() -> MarketplaceCursorErrorBuilder {
        <MarketplaceCursorErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplaceCursorErrorBuilder {
    error: Option<MarketplaceCursorErrorCode>,
    code: Option<String>,
    message: Option<String>,
    retryable: Option<bool>,
}

impl MarketplaceCursorErrorBuilder {
    pub fn error(mut self, value: MarketplaceCursorErrorCode) -> Self {
        self.error = Some(value);
        self
    }

    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn retryable(mut self, value: bool) -> Self {
        self.retryable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketplaceCursorError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](MarketplaceCursorErrorBuilder::message)
    pub fn build(self) -> Result<MarketplaceCursorError, BuildError> {
        Ok(MarketplaceCursorError {
            error: self.error,
            code: self.code,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            retryable: self.retryable,
        })
    }
}
