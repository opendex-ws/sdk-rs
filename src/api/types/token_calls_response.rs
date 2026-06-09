pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenCallsResponse {
    #[serde(default)]
    pub data: Vec<TokenCallEntry>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
}

impl TokenCallsResponse {
    pub fn builder() -> TokenCallsResponseBuilder {
        <TokenCallsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenCallsResponseBuilder {
    data: Option<Vec<TokenCallEntry>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl TokenCallsResponseBuilder {
    pub fn data(mut self, value: Vec<TokenCallEntry>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenCallsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](TokenCallsResponseBuilder::data)
    /// - [`has_more`](TokenCallsResponseBuilder::has_more)
    /// - [`limit`](TokenCallsResponseBuilder::limit)
    /// - [`page`](TokenCallsResponseBuilder::page)
    pub fn build(self) -> Result<TokenCallsResponse, BuildError> {
        Ok(TokenCallsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
            limit: self
                .limit
                .ok_or_else(|| BuildError::missing_field("limit"))?,
            page: self.page.ok_or_else(|| BuildError::missing_field("page"))?,
        })
    }
}
