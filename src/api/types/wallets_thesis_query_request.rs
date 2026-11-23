pub use crate::prelude::*;

/// Query parameters for wallets_thesis
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WalletsThesisQueryRequest {
    /// Chain to read. Defaults to `SOL`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Only theses about this token. Requires `chain`.
    #[serde(rename = "tokenAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_address: Option<String>,
    /// Only theses from wallets you curated. Requires authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curated: Option<bool>,
    /// Labels to include. Accepts bracketed, repeated, and CSV values. A thesis matches when its author
    /// carries any of them. Omit for every label.
    pub labels: Vec<Option<String>>,
    /// Sources to include. Accepts bracketed, repeated, and CSV values. Omit for every
    /// source. `source` is accepted as an alias.
    pub sources: Vec<Option<String>>,
    /// Inclusive floor on market cap in USD at post time.
    #[serde(rename = "minMarketcapUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_marketcap_usd: Option<f64>,
    /// Only theses posted before this Unix epoch second.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<i64>,
    /// Only theses posted after this Unix epoch second.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<i64>,
    /// Opaque page selector from a previous response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl WalletsThesisQueryRequest {
    pub fn builder() -> WalletsThesisQueryRequestBuilder {
        <WalletsThesisQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletsThesisQueryRequestBuilder {
    chain: Option<Chain>,
    token_address: Option<String>,
    curated: Option<bool>,
    labels: Option<Vec<Option<String>>>,
    sources: Option<Vec<Option<String>>>,
    min_marketcap_usd: Option<f64>,
    before: Option<i64>,
    after: Option<i64>,
    cursor: Option<String>,
}

impl WalletsThesisQueryRequestBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    pub fn curated(mut self, value: bool) -> Self {
        self.curated = Some(value);
        self
    }

    pub fn labels(mut self, value: Vec<Option<String>>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn sources(mut self, value: Vec<Option<String>>) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn min_marketcap_usd(mut self, value: f64) -> Self {
        self.min_marketcap_usd = Some(value);
        self
    }

    pub fn before(mut self, value: i64) -> Self {
        self.before = Some(value);
        self
    }

    pub fn after(mut self, value: i64) -> Self {
        self.after = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WalletsThesisQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`labels`](WalletsThesisQueryRequestBuilder::labels)
    /// - [`sources`](WalletsThesisQueryRequestBuilder::sources)
    pub fn build(self) -> Result<WalletsThesisQueryRequest, BuildError> {
        Ok(WalletsThesisQueryRequest {
            chain: self.chain,
            token_address: self.token_address,
            curated: self.curated,
            labels: self
                .labels
                .ok_or_else(|| BuildError::missing_field("labels"))?,
            sources: self
                .sources
                .ok_or_else(|| BuildError::missing_field("sources"))?,
            min_marketcap_usd: self.min_marketcap_usd,
            before: self.before,
            after: self.after,
            cursor: self.cursor,
        })
    }
}
