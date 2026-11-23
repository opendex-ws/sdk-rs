pub use crate::prelude::*;

/// Why a tick has no quote: the same codes as the REST endpoint's errors
/// (`NO_ROUTE`, `NO_OUTPUT`, `INSUFFICIENT_LIQUIDITY`, `TOO_MANY_ACCOUNTS`,
/// `UNTRADEABLE_MINT`, `SERVICE_UNAVAILABLE`,...).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeQuoteStreamError {
    pub code: String,
    pub message: String,
}

impl TradeQuoteStreamError {
    pub fn builder() -> TradeQuoteStreamErrorBuilder {
        <TradeQuoteStreamErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeQuoteStreamErrorBuilder {
    code: Option<String>,
    message: Option<String>,
}

impl TradeQuoteStreamErrorBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TradeQuoteStreamError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](TradeQuoteStreamErrorBuilder::code)
    /// - [`message`](TradeQuoteStreamErrorBuilder::message)
    pub fn build(self) -> Result<TradeQuoteStreamError, BuildError> {
        Ok(TradeQuoteStreamError {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
