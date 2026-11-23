pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketWithdrawRequest {
    /// pUSD as a decimal string, at most 6 decimals, greater than zero.
    pub amount: String,
    /// Polygon address. Must not be zero or the deposit wallet.
    pub destination: String,
}

impl PolymarketWithdrawRequest {
    pub fn builder() -> PolymarketWithdrawRequestBuilder {
        <PolymarketWithdrawRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketWithdrawRequestBuilder {
    amount: Option<String>,
    destination: Option<String>,
}

impl PolymarketWithdrawRequestBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn destination(mut self, value: impl Into<String>) -> Self {
        self.destination = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketWithdrawRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](PolymarketWithdrawRequestBuilder::amount)
    /// - [`destination`](PolymarketWithdrawRequestBuilder::destination)
    pub fn build(self) -> Result<PolymarketWithdrawRequest, BuildError> {
        Ok(PolymarketWithdrawRequest {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            destination: self
                .destination
                .ok_or_else(|| BuildError::missing_field("destination"))?,
        })
    }
}
