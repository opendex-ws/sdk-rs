pub use crate::prelude::*;

/// Resolved source state for the wallets page. When available, `wallets` contains the page's source descriptor; if source activation fails, the descriptor is omitted and the failure is reported separately in `sourceFailures`. Clients should also accept `null` for `wallets` and must not interpret a missing or `null` descriptor as an empty wallet result.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct WalletPageSourceStates {
    /// The wallet-page source descriptor, when available. The server omits this property when no descriptor is available; clients should also accept `null`. A missing or `null` descriptor does not mean that the wallet result is empty; check subscription failure metadata when present.
    pub wallets: Option<PageSourceDescriptor>,
}

impl WalletPageSourceStates {
    pub fn builder() -> WalletPageSourceStatesBuilder {
        <WalletPageSourceStatesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletPageSourceStatesBuilder {
    wallets: Option<PageSourceDescriptor>,
}

impl WalletPageSourceStatesBuilder {
    pub fn wallets(mut self, value: PageSourceDescriptor) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletPageSourceStates`].
    pub fn build(self) -> Result<WalletPageSourceStates, BuildError> {
        Ok(WalletPageSourceStates {
            wallets: self.wallets,
        })
    }
}
