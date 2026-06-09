pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaginatedWalletSwapResponse {
    #[serde(default)]
    pub data: Vec<WalletSwap>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
}

impl PaginatedWalletSwapResponse {
    pub fn builder() -> PaginatedWalletSwapResponseBuilder {
        <PaginatedWalletSwapResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaginatedWalletSwapResponseBuilder {
    data: Option<Vec<WalletSwap>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl PaginatedWalletSwapResponseBuilder {
    pub fn data(mut self, value: Vec<WalletSwap>) -> Self {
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

    /// Consumes the builder and constructs a [`PaginatedWalletSwapResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PaginatedWalletSwapResponseBuilder::data)
    /// - [`has_more`](PaginatedWalletSwapResponseBuilder::has_more)
    /// - [`limit`](PaginatedWalletSwapResponseBuilder::limit)
    /// - [`page`](PaginatedWalletSwapResponseBuilder::page)
    pub fn build(self) -> Result<PaginatedWalletSwapResponse, BuildError> {
        Ok(PaginatedWalletSwapResponse {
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
