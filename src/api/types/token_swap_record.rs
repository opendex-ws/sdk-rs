pub use crate::prelude::*;

/// A token swap record with swap details, the transaction hash, and a fee breakdown.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenSwapRecord {
    #[serde(flatten)]
    pub token_swap_entry_fields: TokenSwapEntry,
    /// Gas, MEV, platform, and creator fees for this swap, plus cashback, in USD and native currency.
    pub fees: TokenSwapFees,
    /// on-chain transaction hash identifying the transaction that contains this token swap.
    #[serde(rename = "txHash")]
    pub tx_hash: String,
}

impl TokenSwapRecord {
    pub fn builder() -> TokenSwapRecordBuilder {
        <TokenSwapRecordBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSwapRecordBuilder {
    token_swap_entry_fields: Option<TokenSwapEntry>,
    fees: Option<TokenSwapFees>,
    tx_hash: Option<String>,
}

impl TokenSwapRecordBuilder {
    pub fn token_swap_entry_fields(mut self, value: TokenSwapEntry) -> Self {
        self.token_swap_entry_fields = Some(value);
        self
    }

    pub fn fees(mut self, value: TokenSwapFees) -> Self {
        self.fees = Some(value);
        self
    }

    pub fn tx_hash(mut self, value: impl Into<String>) -> Self {
        self.tx_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenSwapRecord`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_swap_entry_fields`](TokenSwapRecordBuilder::token_swap_entry_fields)
    /// - [`fees`](TokenSwapRecordBuilder::fees)
    /// - [`tx_hash`](TokenSwapRecordBuilder::tx_hash)
    pub fn build(self) -> Result<TokenSwapRecord, BuildError> {
        Ok(TokenSwapRecord {
            token_swap_entry_fields: self
                .token_swap_entry_fields
                .ok_or_else(|| BuildError::missing_field("token_swap_entry_fields"))?,
            fees: self.fees.ok_or_else(|| BuildError::missing_field("fees"))?,
            tx_hash: self
                .tx_hash
                .ok_or_else(|| BuildError::missing_field("tx_hash"))?,
        })
    }
}
