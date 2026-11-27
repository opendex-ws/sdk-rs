pub use crate::prelude::*;

/// Query parameters for bots_get_active_trades
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotsGetActiveTradesQueryRequest {
    /// Maximum trades in the page. Defaults to 20 and is capped at 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Cursor from a previous page. Omit it for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Only return trades on this token. Omit it to include every token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<Address>,
    /// Only return trades on this chain. Omit it to include every chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
}

impl BotsGetActiveTradesQueryRequest {
    pub fn builder() -> BotsGetActiveTradesQueryRequestBuilder {
        <BotsGetActiveTradesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsGetActiveTradesQueryRequestBuilder {
    limit: Option<i64>,
    cursor: Option<String>,
    token: Option<Address>,
    chain: Option<Chain>,
}

impl BotsGetActiveTradesQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn token(mut self, value: Address) -> Self {
        self.token = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsGetActiveTradesQueryRequest`].
    pub fn build(self) -> Result<BotsGetActiveTradesQueryRequest, BuildError> {
        Ok(BotsGetActiveTradesQueryRequest {
            limit: self.limit,
            cursor: self.cursor,
            token: self.token,
            chain: self.chain,
        })
    }
}

