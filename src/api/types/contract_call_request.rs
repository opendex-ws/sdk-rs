pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ContractCallRequest {
    /// The chain for the unsigned transaction. Set this field to `SOL`.
    pub chain: Chain,
    /// Hex-encoded unsigned Solana VersionedTransaction.
    #[serde(rename = "unsignedTransaction")]
    pub unsigned_transaction: String,
}

impl ContractCallRequest {
    pub fn builder() -> ContractCallRequestBuilder {
        <ContractCallRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ContractCallRequestBuilder {
    chain: Option<Chain>,
    unsigned_transaction: Option<String>,
}

impl ContractCallRequestBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn unsigned_transaction(mut self, value: impl Into<String>) -> Self {
        self.unsigned_transaction = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ContractCallRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](ContractCallRequestBuilder::chain)
    /// - [`unsigned_transaction`](ContractCallRequestBuilder::unsigned_transaction)
    pub fn build(self) -> Result<ContractCallRequest, BuildError> {
        Ok(ContractCallRequest {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            unsigned_transaction: self
                .unsigned_transaction
                .ok_or_else(|| BuildError::missing_field("unsigned_transaction"))?,
        })
    }
}
