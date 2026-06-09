pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct HoldersResponse {
    #[serde(default)]
    pub chart: HolderChart,
    #[serde(default)]
    pub data: Vec<HolderItem>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(rename = "holdersCount")]
    #[serde(default)]
    pub holders_count: i64,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
}

impl HoldersResponse {
    pub fn builder() -> HoldersResponseBuilder {
        <HoldersResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HoldersResponseBuilder {
    chart: Option<HolderChart>,
    data: Option<Vec<HolderItem>>,
    has_more: Option<bool>,
    holders_count: Option<i64>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl HoldersResponseBuilder {
    pub fn chart(mut self, value: HolderChart) -> Self {
        self.chart = Some(value);
        self
    }

    pub fn data(mut self, value: Vec<HolderItem>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    pub fn holders_count(mut self, value: i64) -> Self {
        self.holders_count = Some(value);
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

    /// Consumes the builder and constructs a [`HoldersResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chart`](HoldersResponseBuilder::chart)
    /// - [`data`](HoldersResponseBuilder::data)
    /// - [`has_more`](HoldersResponseBuilder::has_more)
    /// - [`holders_count`](HoldersResponseBuilder::holders_count)
    /// - [`limit`](HoldersResponseBuilder::limit)
    /// - [`page`](HoldersResponseBuilder::page)
    pub fn build(self) -> Result<HoldersResponse, BuildError> {
        Ok(HoldersResponse {
            chart: self
                .chart
                .ok_or_else(|| BuildError::missing_field("chart"))?,
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
            holders_count: self
                .holders_count
                .ok_or_else(|| BuildError::missing_field("holders_count"))?,
            limit: self
                .limit
                .ok_or_else(|| BuildError::missing_field("limit"))?,
            page: self.page.ok_or_else(|| BuildError::missing_field("page"))?,
        })
    }
}
