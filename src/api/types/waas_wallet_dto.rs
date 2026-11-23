pub use crate::prelude::*;

/// Identifies a wallet by its chain identifier and public key.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WaasWalletDto {
    /// Decimal string identifying the chain: "900" for Solana or "4663" for RH.
    #[serde(rename = "chainId")]
    pub chain_id: String,
    /// Public key identifying the wallet on the specified chain.
    #[serde(rename = "publicKey")]
    pub public_key: String,
}

impl WaasWalletDto {
    pub fn builder() -> WaasWalletDtoBuilder {
        <WaasWalletDtoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WaasWalletDtoBuilder {
    chain_id: Option<String>,
    public_key: Option<String>,
}

impl WaasWalletDtoBuilder {
    pub fn chain_id(mut self, value: impl Into<String>) -> Self {
        self.chain_id = Some(value.into());
        self
    }

    pub fn public_key(mut self, value: impl Into<String>) -> Self {
        self.public_key = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WaasWalletDto`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain_id`](WaasWalletDtoBuilder::chain_id)
    /// - [`public_key`](WaasWalletDtoBuilder::public_key)
    pub fn build(self) -> Result<WaasWalletDto, BuildError> {
        Ok(WaasWalletDto {
            chain_id: self
                .chain_id
                .ok_or_else(|| BuildError::missing_field("chain_id"))?,
            public_key: self
                .public_key
                .ok_or_else(|| BuildError::missing_field("public_key"))?,
        })
    }
}
