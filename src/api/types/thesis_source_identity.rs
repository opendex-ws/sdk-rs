pub use crate::prelude::*;

/// A thesis author: a labeled wallet that posts on Pump.fun or Fomo.
/// The id is the wallet address, the same identity the labeled-wallet directory
/// and the chart markers use, so a wallet found in `/v2/wallets/feed` can be
/// added to a list directly.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ThesisSourceIdentity {
    #[serde(flatten)]
    pub watchlist_source_base_fields: WatchlistSourceBase,
    pub chain: ThesisSourceIdentityChain,
    /// The platform the author posts on.
    pub source: ThesisSourceIdentitySource,
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl ThesisSourceIdentity {
    pub fn builder() -> ThesisSourceIdentityBuilder {
        <ThesisSourceIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ThesisSourceIdentityBuilder {
    watchlist_source_base_fields: Option<WatchlistSourceBase>,
    chain: Option<ThesisSourceIdentityChain>,
    source: Option<ThesisSourceIdentitySource>,
    wallet_address: Option<Address>,
}

impl ThesisSourceIdentityBuilder {
    pub fn watchlist_source_base_fields(mut self, value: WatchlistSourceBase) -> Self {
        self.watchlist_source_base_fields = Some(value);
        self
    }

    pub fn chain(mut self, value: ThesisSourceIdentityChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn source(mut self, value: ThesisSourceIdentitySource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ThesisSourceIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`watchlist_source_base_fields`](ThesisSourceIdentityBuilder::watchlist_source_base_fields)
    /// - [`chain`](ThesisSourceIdentityBuilder::chain)
    /// - [`source`](ThesisSourceIdentityBuilder::source)
    /// - [`wallet_address`](ThesisSourceIdentityBuilder::wallet_address)
    pub fn build(self) -> Result<ThesisSourceIdentity, BuildError> {
        Ok(ThesisSourceIdentity {
            watchlist_source_base_fields: self
                .watchlist_source_base_fields
                .ok_or_else(|| BuildError::missing_field("watchlist_source_base_fields"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
