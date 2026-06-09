pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WalletConnectRequest {
    /// Base58-encoded Solana public key.
    #[serde(default)]
    pub address: String,
    /// Base58-encoded detached signature of the challenge message.
    #[serde(default)]
    pub signature: String,
}

impl WalletConnectRequest {
    pub fn builder() -> WalletConnectRequestBuilder {
        <WalletConnectRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletConnectRequestBuilder {
    address: Option<String>,
    signature: Option<String>,
}

impl WalletConnectRequestBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn signature(mut self, value: impl Into<String>) -> Self {
        self.signature = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WalletConnectRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](WalletConnectRequestBuilder::address)
    /// - [`signature`](WalletConnectRequestBuilder::signature)
    pub fn build(self) -> Result<WalletConnectRequest, BuildError> {
        Ok(WalletConnectRequest {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            signature: self
                .signature
                .ok_or_else(|| BuildError::missing_field("signature"))?,
        })
    }
}
