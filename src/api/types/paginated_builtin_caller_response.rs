pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PaginatedBuiltinCallerResponse {
    #[serde(default)]
    pub data: Vec<BuiltinCaller>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
}

impl PaginatedBuiltinCallerResponse {
    pub fn builder() -> PaginatedBuiltinCallerResponseBuilder {
        <PaginatedBuiltinCallerResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaginatedBuiltinCallerResponseBuilder {
    data: Option<Vec<BuiltinCaller>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl PaginatedBuiltinCallerResponseBuilder {
    pub fn data(mut self, value: Vec<BuiltinCaller>) -> Self {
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

    /// Consumes the builder and constructs a [`PaginatedBuiltinCallerResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PaginatedBuiltinCallerResponseBuilder::data)
    /// - [`has_more`](PaginatedBuiltinCallerResponseBuilder::has_more)
    /// - [`limit`](PaginatedBuiltinCallerResponseBuilder::limit)
    /// - [`page`](PaginatedBuiltinCallerResponseBuilder::page)
    pub fn build(self) -> Result<PaginatedBuiltinCallerResponse, BuildError> {
        Ok(PaginatedBuiltinCallerResponse {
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
