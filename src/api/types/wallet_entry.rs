pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WalletEntry {
    #[serde(default)]
    pub address: Address,
    #[serde(default)]
    pub name: String,
}

impl WalletEntry {
    pub fn builder() -> WalletEntryBuilder {
        <WalletEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletEntryBuilder {
    address: Option<Address>,
    name: Option<String>,
}

impl WalletEntryBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WalletEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](WalletEntryBuilder::address)
    /// - [`name`](WalletEntryBuilder::name)
    pub fn build(self) -> Result<WalletEntry, BuildError> {
        Ok(WalletEntry {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
