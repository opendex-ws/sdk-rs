pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradesResponse {
    #[serde(default)]
    pub data: Vec<TradeItem>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
}

impl TradesResponse {
    pub fn builder() -> TradesResponseBuilder {
        <TradesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradesResponseBuilder {
    data: Option<Vec<TradeItem>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl TradesResponseBuilder {
    pub fn data(mut self, value: Vec<TradeItem>) -> Self {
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

    /// Consumes the builder and constructs a [`TradesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](TradesResponseBuilder::data)
    /// - [`has_more`](TradesResponseBuilder::has_more)
    /// - [`limit`](TradesResponseBuilder::limit)
    /// - [`page`](TradesResponseBuilder::page)
    pub fn build(self) -> Result<TradesResponse, BuildError> {
        Ok(TradesResponse {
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
