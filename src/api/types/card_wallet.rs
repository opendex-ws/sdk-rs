pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CardWallet {
    pub address: String,
    pub chain: String,
}

impl CardWallet {
    pub fn builder() -> CardWalletBuilder {
        <CardWalletBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CardWalletBuilder {
    address: Option<String>,
    chain: Option<String>,
}

impl CardWalletBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn chain(mut self, value: impl Into<String>) -> Self {
        self.chain = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CardWallet`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](CardWalletBuilder::address)
    /// - [`chain`](CardWalletBuilder::chain)
    pub fn build(self) -> Result<CardWallet, BuildError> {
        Ok(CardWallet {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
        })
    }
}
