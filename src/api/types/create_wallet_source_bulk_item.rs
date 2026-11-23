pub use crate::prelude::*;

/// Wallet source to create in a bulk request. Provide a valid `walletAddress` for the selected chain, use SOL and RH for chain, and provide a name containing at least one non-whitespace character.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateWalletSourceBulkItem {
    /// Chain associated with the wallet address. Accepted values are SOL and RH.
    pub chain: Chain,
    /// Display name for the wallet source. It cannot be blank.
    pub name: String,
    /// Address of the wallet to track. It must be valid for `chain`, or the result is `INVALID`. EVM addresses are checksummed.
    #[serde(rename = "walletAddress")]
    pub wallet_address: String,
}

impl CreateWalletSourceBulkItem {
    pub fn builder() -> CreateWalletSourceBulkItemBuilder {
        <CreateWalletSourceBulkItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateWalletSourceBulkItemBuilder {
    chain: Option<Chain>,
    name: Option<String>,
    wallet_address: Option<String>,
}

impl CreateWalletSourceBulkItemBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn wallet_address(mut self, value: impl Into<String>) -> Self {
        self.wallet_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateWalletSourceBulkItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](CreateWalletSourceBulkItemBuilder::chain)
    /// - [`name`](CreateWalletSourceBulkItemBuilder::name)
    /// - [`wallet_address`](CreateWalletSourceBulkItemBuilder::wallet_address)
    pub fn build(self) -> Result<CreateWalletSourceBulkItem, BuildError> {
        Ok(CreateWalletSourceBulkItem {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
