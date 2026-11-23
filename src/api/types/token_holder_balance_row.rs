pub use crate::prelude::*;

/// A holder balance record with wallet address, token and USD balances, ownership percentage, an optional label, and the block height at which the balance was recorded.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenHolderBalanceRow {
    #[serde(flatten)]
    pub token_holder_fields: TokenHolder,
    /// Non-negative block height at which this holder balance was recorded; this value is not a timestamp.
    #[serde(rename = "blockNumber")]
    pub block_number: i64,
}

impl TokenHolderBalanceRow {
    pub fn builder() -> TokenHolderBalanceRowBuilder {
        <TokenHolderBalanceRowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenHolderBalanceRowBuilder {
    token_holder_fields: Option<TokenHolder>,
    block_number: Option<i64>,
}

impl TokenHolderBalanceRowBuilder {
    pub fn token_holder_fields(mut self, value: TokenHolder) -> Self {
        self.token_holder_fields = Some(value);
        self
    }

    pub fn block_number(mut self, value: i64) -> Self {
        self.block_number = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenHolderBalanceRow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_holder_fields`](TokenHolderBalanceRowBuilder::token_holder_fields)
    /// - [`block_number`](TokenHolderBalanceRowBuilder::block_number)
    pub fn build(self) -> Result<TokenHolderBalanceRow, BuildError> {
        Ok(TokenHolderBalanceRow {
            token_holder_fields: self
                .token_holder_fields
                .ok_or_else(|| BuildError::missing_field("token_holder_fields"))?,
            block_number: self
                .block_number
                .ok_or_else(|| BuildError::missing_field("block_number"))?,
        })
    }
}
