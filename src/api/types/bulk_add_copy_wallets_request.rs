pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BulkAddCopyWalletsRequest {
    pub chain: SupportedChainName,
    #[serde(default)]
    pub wallets: Vec<WalletEntry>,
}

impl BulkAddCopyWalletsRequest {
    pub fn builder() -> BulkAddCopyWalletsRequestBuilder {
        <BulkAddCopyWalletsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkAddCopyWalletsRequestBuilder {
    chain: Option<SupportedChainName>,
    wallets: Option<Vec<WalletEntry>>,
}

impl BulkAddCopyWalletsRequestBuilder {
    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn wallets(mut self, value: Vec<WalletEntry>) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkAddCopyWalletsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](BulkAddCopyWalletsRequestBuilder::chain)
    /// - [`wallets`](BulkAddCopyWalletsRequestBuilder::wallets)
    pub fn build(self) -> Result<BulkAddCopyWalletsRequest, BuildError> {
        Ok(BulkAddCopyWalletsRequest {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            wallets: self
                .wallets
                .ok_or_else(|| BuildError::missing_field("wallets"))?,
        })
    }
}
