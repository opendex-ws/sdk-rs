pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PaginatedTradeResponse {
    #[serde(default)]
    pub data: Vec<TradeResponse>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
}

impl PaginatedTradeResponse {
    pub fn builder() -> PaginatedTradeResponseBuilder {
        <PaginatedTradeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaginatedTradeResponseBuilder {
    data: Option<Vec<TradeResponse>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl PaginatedTradeResponseBuilder {
    pub fn data(mut self, value: Vec<TradeResponse>) -> Self {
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

    /// Consumes the builder and constructs a [`PaginatedTradeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PaginatedTradeResponseBuilder::data)
    /// - [`has_more`](PaginatedTradeResponseBuilder::has_more)
    /// - [`limit`](PaginatedTradeResponseBuilder::limit)
    /// - [`page`](PaginatedTradeResponseBuilder::page)
    pub fn build(self) -> Result<PaginatedTradeResponse, BuildError> {
        Ok(PaginatedTradeResponse {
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
