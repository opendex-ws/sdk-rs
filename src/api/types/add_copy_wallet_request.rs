pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AddCopyWalletRequest {
    #[serde(default)]
    pub address: Address,
    pub chain: SupportedChainName,
    #[serde(default)]
    pub name: String,
}

impl AddCopyWalletRequest {
    pub fn builder() -> AddCopyWalletRequestBuilder {
        <AddCopyWalletRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddCopyWalletRequestBuilder {
    address: Option<Address>,
    chain: Option<SupportedChainName>,
    name: Option<String>,
}

impl AddCopyWalletRequestBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AddCopyWalletRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](AddCopyWalletRequestBuilder::address)
    /// - [`chain`](AddCopyWalletRequestBuilder::chain)
    /// - [`name`](AddCopyWalletRequestBuilder::name)
    pub fn build(self) -> Result<AddCopyWalletRequest, BuildError> {
        Ok(AddCopyWalletRequest {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
