pub use crate::prelude::*;

/// Options for selecting which wallet data sources are included in a wallet page response. Unknown properties are rejected.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WalletPageRequest {
    /// Optional selection of wallet data sources for the page response. If omitted, it defaults to an empty selection object, and the authenticated `user:wallets` source is always included. Omitting `wallets`, setting it to `{}`, or setting it to `null` does not disable that source. `sources` must be an object; `null` and unknown properties are rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<WalletPageSources>,
}

impl WalletPageRequest {
    pub fn builder() -> WalletPageRequestBuilder {
        <WalletPageRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletPageRequestBuilder {
    sources: Option<WalletPageSources>,
}

impl WalletPageRequestBuilder {
    pub fn sources(mut self, value: WalletPageSources) -> Self {
        self.sources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletPageRequest`].
    pub fn build(self) -> Result<WalletPageRequest, BuildError> {
        Ok(WalletPageRequest {
            sources: self.sources,
        })
    }
}
