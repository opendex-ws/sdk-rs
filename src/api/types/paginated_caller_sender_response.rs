pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaginatedCallerSenderResponse {
    #[serde(default)]
    pub data: Vec<CallerSender>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
}

impl PaginatedCallerSenderResponse {
    pub fn builder() -> PaginatedCallerSenderResponseBuilder {
        <PaginatedCallerSenderResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaginatedCallerSenderResponseBuilder {
    data: Option<Vec<CallerSender>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl PaginatedCallerSenderResponseBuilder {
    pub fn data(mut self, value: Vec<CallerSender>) -> Self {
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

    /// Consumes the builder and constructs a [`PaginatedCallerSenderResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PaginatedCallerSenderResponseBuilder::data)
    /// - [`has_more`](PaginatedCallerSenderResponseBuilder::has_more)
    /// - [`limit`](PaginatedCallerSenderResponseBuilder::limit)
    /// - [`page`](PaginatedCallerSenderResponseBuilder::page)
    pub fn build(self) -> Result<PaginatedCallerSenderResponse, BuildError> {
        Ok(PaginatedCallerSenderResponse {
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
