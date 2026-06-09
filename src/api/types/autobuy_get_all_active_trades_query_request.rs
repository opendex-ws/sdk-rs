pub use crate::prelude::*;

/// Query parameters for autobuy_get_all_active_trades
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutobuyGetAllActiveTradesQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl AutobuyGetAllActiveTradesQueryRequest {
    pub fn builder() -> AutobuyGetAllActiveTradesQueryRequestBuilder {
        <AutobuyGetAllActiveTradesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutobuyGetAllActiveTradesQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl AutobuyGetAllActiveTradesQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutobuyGetAllActiveTradesQueryRequest`].
    pub fn build(self) -> Result<AutobuyGetAllActiveTradesQueryRequest, BuildError> {
        Ok(AutobuyGetAllActiveTradesQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
