pub use crate::prelude::*;

/// Copy-trade wallet source entry identified by its display name, wallet address, unique identifier, and chain.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SourceWalletEntry {
    /// Chain on which the source wallet resides.
    pub chain: Chain,
    /// Unique identifier for the copy-trade wallet source entry.
    pub id: String,
    /// Display name assigned to this copy-trade wallet source entry.
    pub name: String,
    /// Address of the copy-trade wallet.
    #[serde(rename = "walletAddress")]
    pub wallet_address: WalletAddress,
}

impl SourceWalletEntry {
    pub fn builder() -> SourceWalletEntryBuilder {
        <SourceWalletEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SourceWalletEntryBuilder {
    chain: Option<Chain>,
    id: Option<String>,
    name: Option<String>,
    wallet_address: Option<WalletAddress>,
}

impl SourceWalletEntryBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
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

    pub fn wallet_address(mut self, value: WalletAddress) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SourceWalletEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](SourceWalletEntryBuilder::chain)
    /// - [`id`](SourceWalletEntryBuilder::id)
    /// - [`name`](SourceWalletEntryBuilder::name)
    /// - [`wallet_address`](SourceWalletEntryBuilder::wallet_address)
    pub fn build(self) -> Result<SourceWalletEntry, BuildError> {
        Ok(SourceWalletEntry {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
