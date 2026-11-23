pub use crate::prelude::*;

/// Best-effort response for bulk wallet-source creation, containing newly created wallet-source identities and one outcome for each submitted item.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateWalletSourceBulkResponse {
    /// One result for each submitted wallet, in the same order.
    pub results: Vec<CreateWalletSourceBulkResult>,
    /// The wallet sources that were created, in input order. Use `results` for the outcome of every input.
    pub wallets: Vec<WalletSourceIdentity>,
}

impl CreateWalletSourceBulkResponse {
    pub fn builder() -> CreateWalletSourceBulkResponseBuilder {
        <CreateWalletSourceBulkResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateWalletSourceBulkResponseBuilder {
    results: Option<Vec<CreateWalletSourceBulkResult>>,
    wallets: Option<Vec<WalletSourceIdentity>>,
}

impl CreateWalletSourceBulkResponseBuilder {
    pub fn results(mut self, value: Vec<CreateWalletSourceBulkResult>) -> Self {
        self.results = Some(value);
        self
    }

    pub fn wallets(mut self, value: Vec<WalletSourceIdentity>) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateWalletSourceBulkResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`results`](CreateWalletSourceBulkResponseBuilder::results)
    /// - [`wallets`](CreateWalletSourceBulkResponseBuilder::wallets)
    pub fn build(self) -> Result<CreateWalletSourceBulkResponse, BuildError> {
        Ok(CreateWalletSourceBulkResponse {
            results: self
                .results
                .ok_or_else(|| BuildError::missing_field("results"))?,
            wallets: self
                .wallets
                .ok_or_else(|| BuildError::missing_field("wallets"))?,
        })
    }
}
