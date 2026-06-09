pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ReferrerWallet {
    #[serde(default)]
    pub address: Address,
    pub chain: SupportedChainName,
}

impl ReferrerWallet {
    pub fn builder() -> ReferrerWalletBuilder {
        <ReferrerWalletBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReferrerWalletBuilder {
    address: Option<Address>,
    chain: Option<SupportedChainName>,
}

impl ReferrerWalletBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReferrerWallet`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](ReferrerWalletBuilder::address)
    /// - [`chain`](ReferrerWalletBuilder::chain)
    pub fn build(self) -> Result<ReferrerWallet, BuildError> {
        Ok(ReferrerWallet {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
        })
    }
}
