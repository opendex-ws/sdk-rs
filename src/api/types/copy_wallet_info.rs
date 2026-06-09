pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CopyWalletInfo {
    #[serde(default)]
    pub address: Address,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

impl CopyWalletInfo {
    pub fn builder() -> CopyWalletInfoBuilder {
        <CopyWalletInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CopyWalletInfoBuilder {
    address: Option<Address>,
    id: Option<String>,
    name: Option<String>,
}

impl CopyWalletInfoBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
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

    /// Consumes the builder and constructs a [`CopyWalletInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](CopyWalletInfoBuilder::address)
    /// - [`id`](CopyWalletInfoBuilder::id)
    /// - [`name`](CopyWalletInfoBuilder::name)
    pub fn build(self) -> Result<CopyWalletInfo, BuildError> {
        Ok(CopyWalletInfo {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
