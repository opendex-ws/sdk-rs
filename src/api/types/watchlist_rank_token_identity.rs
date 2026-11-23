pub use crate::prelude::*;

/// Identifies a chain token by its address, network, and display symbol.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistRankTokenIdentity {
    /// Address of the token.
    pub address: String,
    /// Chain for the token.
    pub chain: WatchlistRankTokenIdentityChain,
    /// Display symbol for the token.
    pub symbol: String,
}

impl WatchlistRankTokenIdentity {
    pub fn builder() -> WatchlistRankTokenIdentityBuilder {
        <WatchlistRankTokenIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistRankTokenIdentityBuilder {
    address: Option<String>,
    chain: Option<WatchlistRankTokenIdentityChain>,
    symbol: Option<String>,
}

impl WatchlistRankTokenIdentityBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn chain(mut self, value: WatchlistRankTokenIdentityChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn symbol(mut self, value: impl Into<String>) -> Self {
        self.symbol = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WatchlistRankTokenIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](WatchlistRankTokenIdentityBuilder::address)
    /// - [`chain`](WatchlistRankTokenIdentityBuilder::chain)
    /// - [`symbol`](WatchlistRankTokenIdentityBuilder::symbol)
    pub fn build(self) -> Result<WatchlistRankTokenIdentity, BuildError> {
        Ok(WatchlistRankTokenIdentity {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            symbol: self
                .symbol
                .ok_or_else(|| BuildError::missing_field("symbol"))?,
        })
    }
}
