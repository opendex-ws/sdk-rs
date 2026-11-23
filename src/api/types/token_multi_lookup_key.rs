pub use crate::prelude::*;

/// Identifies a token by its chain and contract or mint address.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TokenMultiLookupKey {
    /// Contract or mint address of the token on the specified chain.
    pub address: Address,
    /// Chain for the token address. Accepted values are SOL and RH.
    pub chain: Chain,
}

impl TokenMultiLookupKey {
    pub fn builder() -> TokenMultiLookupKeyBuilder {
        <TokenMultiLookupKeyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMultiLookupKeyBuilder {
    address: Option<Address>,
    chain: Option<Chain>,
}

impl TokenMultiLookupKeyBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMultiLookupKey`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](TokenMultiLookupKeyBuilder::address)
    /// - [`chain`](TokenMultiLookupKeyBuilder::chain)
    pub fn build(self) -> Result<TokenMultiLookupKey, BuildError> {
        Ok(TokenMultiLookupKey {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
        })
    }
}
