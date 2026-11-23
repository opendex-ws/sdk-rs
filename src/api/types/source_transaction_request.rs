pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SourceTransactionRequest {
    /// Base64 Solana transaction signed by the quoted source wallet.
    #[serde(rename = "signedTransaction")]
    pub signed_transaction: String,
}

impl SourceTransactionRequest {
    pub fn builder() -> SourceTransactionRequestBuilder {
        <SourceTransactionRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SourceTransactionRequestBuilder {
    signed_transaction: Option<String>,
}

impl SourceTransactionRequestBuilder {
    pub fn signed_transaction(mut self, value: impl Into<String>) -> Self {
        self.signed_transaction = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SourceTransactionRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`signed_transaction`](SourceTransactionRequestBuilder::signed_transaction)
    pub fn build(self) -> Result<SourceTransactionRequest, BuildError> {
        Ok(SourceTransactionRequest {
            signed_transaction: self
                .signed_transaction
                .ok_or_else(|| BuildError::missing_field("signed_transaction"))?,
        })
    }
}
