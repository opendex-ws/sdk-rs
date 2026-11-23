pub use crate::prelude::*;

/// Metadata for a token-scoped watchlist call or update event, identifying the chain and token address associated with the feed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TokenWatchlistFeedMeta {
    #[serde(flatten)]
    pub watchlist_call_meta_base_fields: WatchlistCallMetaBase,
    /// Address of the token the feed covers.
    pub address: String,
    /// Chain for the token-scoped watchlist feed. Use it with `address` to identify the feed's token.
    pub chain: TokenWatchlistFeedMetaChain,
}

impl TokenWatchlistFeedMeta {
    pub fn builder() -> TokenWatchlistFeedMetaBuilder {
        <TokenWatchlistFeedMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenWatchlistFeedMetaBuilder {
    watchlist_call_meta_base_fields: Option<WatchlistCallMetaBase>,
    address: Option<String>,
    chain: Option<TokenWatchlistFeedMetaChain>,
}

impl TokenWatchlistFeedMetaBuilder {
    pub fn watchlist_call_meta_base_fields(mut self, value: WatchlistCallMetaBase) -> Self {
        self.watchlist_call_meta_base_fields = Some(value);
        self
    }

    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn chain(mut self, value: TokenWatchlistFeedMetaChain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenWatchlistFeedMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`watchlist_call_meta_base_fields`](TokenWatchlistFeedMetaBuilder::watchlist_call_meta_base_fields)
    /// - [`address`](TokenWatchlistFeedMetaBuilder::address)
    /// - [`chain`](TokenWatchlistFeedMetaBuilder::chain)
    pub fn build(self) -> Result<TokenWatchlistFeedMeta, BuildError> {
        Ok(TokenWatchlistFeedMeta {
            watchlist_call_meta_base_fields: self
                .watchlist_call_meta_base_fields
                .ok_or_else(|| BuildError::missing_field("watchlist_call_meta_base_fields"))?,
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
        })
    }
}
