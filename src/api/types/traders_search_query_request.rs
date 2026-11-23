pub use crate::prelude::*;

/// Query parameters for traders_search
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradersSearchQueryRequest {
    /// Only search wallets on this chain. Omit it to search every chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Window the returned stats are measured over.
    #[serde(rename = "timeRange")]
    pub time_range: WalletTimeRange,
    /// Text to search for, matched as a wallet-address prefix or a
    /// case-insensitive substring of the wallet label.
    pub q: String,
    /// Cursor from a previous page. Omit it for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl TradersSearchQueryRequest {
    pub fn builder() -> TradersSearchQueryRequestBuilder {
        <TradersSearchQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradersSearchQueryRequestBuilder {
    chain: Option<Chain>,
    time_range: Option<WalletTimeRange>,
    q: Option<String>,
    cursor: Option<String>,
}

impl TradersSearchQueryRequestBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn time_range(mut self, value: WalletTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    pub fn q(mut self, value: impl Into<String>) -> Self {
        self.q = Some(value.into());
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TradersSearchQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`time_range`](TradersSearchQueryRequestBuilder::time_range)
    /// - [`q`](TradersSearchQueryRequestBuilder::q)
    pub fn build(self) -> Result<TradersSearchQueryRequest, BuildError> {
        Ok(TradersSearchQueryRequest {
            chain: self.chain,
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
            q: self.q.ok_or_else(|| BuildError::missing_field("q"))?,
            cursor: self.cursor,
        })
    }
}
