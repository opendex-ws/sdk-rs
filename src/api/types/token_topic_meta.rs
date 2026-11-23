pub use crate::prelude::*;

/// Identifies the chain and address scope of a token-related WebSocket event.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TokenTopicMeta {
    /// Address of the token.
    pub address: Address,
    /// Chain for the address. Interpret the accompanying address according to this network.
    pub chain: Chain,
}

impl TokenTopicMeta {
    pub fn builder() -> TokenTopicMetaBuilder {
        <TokenTopicMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenTopicMetaBuilder {
    address: Option<Address>,
    chain: Option<Chain>,
}

impl TokenTopicMetaBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenTopicMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](TokenTopicMetaBuilder::address)
    /// - [`chain`](TokenTopicMetaBuilder::chain)
    pub fn build(self) -> Result<TokenTopicMeta, BuildError> {
        Ok(TokenTopicMeta {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
        })
    }
}
