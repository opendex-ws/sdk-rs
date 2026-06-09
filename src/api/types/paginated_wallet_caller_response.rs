pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaginatedWalletCallerResponse {
    #[serde(default)]
    pub data: Vec<WalletCaller>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
}

impl PaginatedWalletCallerResponse {
    pub fn builder() -> PaginatedWalletCallerResponseBuilder {
        <PaginatedWalletCallerResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaginatedWalletCallerResponseBuilder {
    data: Option<Vec<WalletCaller>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl PaginatedWalletCallerResponseBuilder {
    pub fn data(mut self, value: Vec<WalletCaller>) -> Self {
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

    /// Consumes the builder and constructs a [`PaginatedWalletCallerResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PaginatedWalletCallerResponseBuilder::data)
    /// - [`has_more`](PaginatedWalletCallerResponseBuilder::has_more)
    /// - [`limit`](PaginatedWalletCallerResponseBuilder::limit)
    /// - [`page`](PaginatedWalletCallerResponseBuilder::page)
    pub fn build(self) -> Result<PaginatedWalletCallerResponse, BuildError> {
        Ok(PaginatedWalletCallerResponse {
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
