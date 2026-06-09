pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CopyWalletResponse {
    #[serde(default)]
    pub address: Address,
    pub chain: SupportedChainName,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

impl CopyWalletResponse {
    pub fn builder() -> CopyWalletResponseBuilder {
        <CopyWalletResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CopyWalletResponseBuilder {
    address: Option<Address>,
    chain: Option<SupportedChainName>,
    id: Option<String>,
    name: Option<String>,
}

impl CopyWalletResponseBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CopyWalletResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](CopyWalletResponseBuilder::address)
    /// - [`chain`](CopyWalletResponseBuilder::chain)
    /// - [`id`](CopyWalletResponseBuilder::id)
    /// - [`name`](CopyWalletResponseBuilder::name)
    pub fn build(self) -> Result<CopyWalletResponse, BuildError> {
        Ok(CopyWalletResponse {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
