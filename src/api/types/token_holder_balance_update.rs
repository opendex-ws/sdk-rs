pub use crate::prelude::*;

/// WebSocket update containing the token’s holder balance rows. Each row includes the holder record and the block height at which the balance was observed.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenHolderBalanceUpdate {
    /// Holder balance rows included in a `TOKEN_HOLDER_BALANCES` WebSocket update.
    pub holders: Vec<TokenHolderBalanceRow>,
}

impl TokenHolderBalanceUpdate {
    pub fn builder() -> TokenHolderBalanceUpdateBuilder {
        <TokenHolderBalanceUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenHolderBalanceUpdateBuilder {
    holders: Option<Vec<TokenHolderBalanceRow>>,
}

impl TokenHolderBalanceUpdateBuilder {
    pub fn holders(mut self, value: Vec<TokenHolderBalanceRow>) -> Self {
        self.holders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenHolderBalanceUpdate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`holders`](TokenHolderBalanceUpdateBuilder::holders)
    pub fn build(self) -> Result<TokenHolderBalanceUpdate, BuildError> {
        Ok(TokenHolderBalanceUpdate {
            holders: self
                .holders
                .ok_or_else(|| BuildError::missing_field("holders"))?,
        })
    }
}
