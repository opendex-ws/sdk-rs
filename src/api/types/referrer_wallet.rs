pub use crate::prelude::*;

/// A referrer's wallet address paired with the chain on which it is used.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ReferrerWallet {
    /// Address of the referrer's wallet.
    pub address: Address,
    /// Chain the wallet is on.
    pub chain: Chain,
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
    chain: Option<Chain>,
}

impl ReferrerWalletBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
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
