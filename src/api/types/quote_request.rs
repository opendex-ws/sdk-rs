pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QuoteRequest {
    /// Decimal USDC, up to 6 decimals. For example `"10.5"` is 10500000 atomic.
    pub amount: String,
}

impl QuoteRequest {
    pub fn builder() -> QuoteRequestBuilder {
        <QuoteRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuoteRequestBuilder {
    amount: Option<String>,
}

impl QuoteRequestBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QuoteRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](QuoteRequestBuilder::amount)
    pub fn build(self) -> Result<QuoteRequest, BuildError> {
        Ok(QuoteRequest {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
        })
    }
}
