pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateWalletSourceBulkRequest {
    /// Wallet sources to create, at most 50. Match outcomes to inputs by `inputIndex`.
    pub wallets: Vec<CreateWalletSourceBulkItem>,
}

impl CreateWalletSourceBulkRequest {
    pub fn builder() -> CreateWalletSourceBulkRequestBuilder {
        <CreateWalletSourceBulkRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateWalletSourceBulkRequestBuilder {
    wallets: Option<Vec<CreateWalletSourceBulkItem>>,
}

impl CreateWalletSourceBulkRequestBuilder {
    pub fn wallets(mut self, value: Vec<CreateWalletSourceBulkItem>) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateWalletSourceBulkRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`wallets`](CreateWalletSourceBulkRequestBuilder::wallets)
    pub fn build(self) -> Result<CreateWalletSourceBulkRequest, BuildError> {
        Ok(CreateWalletSourceBulkRequest {
            wallets: self
                .wallets
                .ok_or_else(|| BuildError::missing_field("wallets"))?,
        })
    }
}
