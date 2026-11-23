pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateWalletSourceRequest {
    /// Chain associated with the wallet address.
    pub chain: Chain,
    /// Display name for the wallet source. It cannot be blank.
    pub name: String,
    /// Address of the wallet to track. It must be valid for `chain`. EVM addresses are returned in checksum form.
    #[serde(rename = "walletAddress")]
    pub wallet_address: String,
}

impl CreateWalletSourceRequest {
    pub fn builder() -> CreateWalletSourceRequestBuilder {
        <CreateWalletSourceRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateWalletSourceRequestBuilder {
    chain: Option<Chain>,
    name: Option<String>,
    wallet_address: Option<String>,
}

impl CreateWalletSourceRequestBuilder {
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

    /// Consumes the builder and constructs a [`CreateWalletSourceRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](CreateWalletSourceRequestBuilder::chain)
    /// - [`name`](CreateWalletSourceRequestBuilder::name)
    /// - [`wallet_address`](CreateWalletSourceRequestBuilder::wallet_address)
    pub fn build(self) -> Result<CreateWalletSourceRequest, BuildError> {
        Ok(CreateWalletSourceRequest {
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
