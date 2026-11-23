pub use crate::prelude::*;

/// Optional configuration for the authenticated user's wallets page source. The `wallets` field may be `null`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WalletPageSources {
    /// Optional fixed configuration for the authenticated user's wallets source. Use `{}`; `null` or omission leaves the source enabled with its default empty parameters. Unknown fields are rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<FixedPageSource>,
}

impl WalletPageSources {
    pub fn builder() -> WalletPageSourcesBuilder {
        <WalletPageSourcesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletPageSourcesBuilder {
    wallets: Option<FixedPageSource>,
}

impl WalletPageSourcesBuilder {
    pub fn wallets(mut self, value: FixedPageSource) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletPageSources`].
    pub fn build(self) -> Result<WalletPageSources, BuildError> {
        Ok(WalletPageSources {
            wallets: self.wallets,
        })
    }
}
