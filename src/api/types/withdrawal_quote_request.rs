pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WithdrawalQuoteRequest {
    pub amount: String,
    #[serde(rename = "destinationChainId")]
    pub destination_chain_id: i64,
    #[serde(rename = "destinationCurrency")]
    pub destination_currency: String,
    pub recipient: String,
}

impl WithdrawalQuoteRequest {
    pub fn builder() -> WithdrawalQuoteRequestBuilder {
        <WithdrawalQuoteRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WithdrawalQuoteRequestBuilder {
    amount: Option<String>,
    destination_chain_id: Option<i64>,
    destination_currency: Option<String>,
    recipient: Option<String>,
}

impl WithdrawalQuoteRequestBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn destination_chain_id(mut self, value: i64) -> Self {
        self.destination_chain_id = Some(value);
        self
    }

    pub fn destination_currency(mut self, value: impl Into<String>) -> Self {
        self.destination_currency = Some(value.into());
        self
    }

    pub fn recipient(mut self, value: impl Into<String>) -> Self {
        self.recipient = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WithdrawalQuoteRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](WithdrawalQuoteRequestBuilder::amount)
    /// - [`destination_chain_id`](WithdrawalQuoteRequestBuilder::destination_chain_id)
    /// - [`destination_currency`](WithdrawalQuoteRequestBuilder::destination_currency)
    /// - [`recipient`](WithdrawalQuoteRequestBuilder::recipient)
    pub fn build(self) -> Result<WithdrawalQuoteRequest, BuildError> {
        Ok(WithdrawalQuoteRequest {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            destination_chain_id: self
                .destination_chain_id
                .ok_or_else(|| BuildError::missing_field("destination_chain_id"))?,
            destination_currency: self
                .destination_currency
                .ok_or_else(|| BuildError::missing_field("destination_currency"))?,
            recipient: self
                .recipient
                .ok_or_else(|| BuildError::missing_field("recipient"))?,
        })
    }
}
