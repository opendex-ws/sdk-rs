pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaginatedTokenSwapResponse {
    #[serde(default)]
    pub data: Vec<TokenSwap>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
}

impl PaginatedTokenSwapResponse {
    pub fn builder() -> PaginatedTokenSwapResponseBuilder {
        <PaginatedTokenSwapResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaginatedTokenSwapResponseBuilder {
    data: Option<Vec<TokenSwap>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl PaginatedTokenSwapResponseBuilder {
    pub fn data(mut self, value: Vec<TokenSwap>) -> Self {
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

    /// Consumes the builder and constructs a [`PaginatedTokenSwapResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PaginatedTokenSwapResponseBuilder::data)
    /// - [`has_more`](PaginatedTokenSwapResponseBuilder::has_more)
    /// - [`limit`](PaginatedTokenSwapResponseBuilder::limit)
    /// - [`page`](PaginatedTokenSwapResponseBuilder::page)
    pub fn build(self) -> Result<PaginatedTokenSwapResponse, BuildError> {
        Ok(PaginatedTokenSwapResponse {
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
