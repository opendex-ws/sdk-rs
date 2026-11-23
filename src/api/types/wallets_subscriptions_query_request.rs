pub use crate::prelude::*;

/// Query parameters for wallets_subscriptions
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WalletsSubscriptionsQueryRequest {
    /// Case-insensitive search over label text and wallet address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Platforms to include. Accepts `sources[]=FOMO`, repeated `sources=FOMO`, and CSV `sources=FOMO,KOL`.
    pub sources: Vec<Option<String>>,
    /// Chain to list. Defaults to `SOL`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Opaque page selector from a previous response's `nextCursor` or
    /// `prevCursor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl WalletsSubscriptionsQueryRequest {
    pub fn builder() -> WalletsSubscriptionsQueryRequestBuilder {
        <WalletsSubscriptionsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletsSubscriptionsQueryRequestBuilder {
    query: Option<String>,
    sources: Option<Vec<Option<String>>>,
    chain: Option<Chain>,
    cursor: Option<String>,
}

impl WalletsSubscriptionsQueryRequestBuilder {
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    pub fn sources(mut self, value: Vec<Option<String>>) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WalletsSubscriptionsQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sources`](WalletsSubscriptionsQueryRequestBuilder::sources)
    pub fn build(self) -> Result<WalletsSubscriptionsQueryRequest, BuildError> {
        Ok(WalletsSubscriptionsQueryRequest {
            query: self.query,
            sources: self
                .sources
                .ok_or_else(|| BuildError::missing_field("sources"))?,
            chain: self.chain,
            cursor: self.cursor,
        })
    }
}
