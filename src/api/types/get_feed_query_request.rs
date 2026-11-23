pub use crate::prelude::*;

/// Query parameters for get_feed
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetFeedQueryRequest {
    pub filters: WatchlistFiltersCore,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl GetFeedQueryRequest {
    pub fn builder() -> GetFeedQueryRequestBuilder {
        <GetFeedQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetFeedQueryRequestBuilder {
    filters: Option<WatchlistFiltersCore>,
    cursor: Option<String>,
}

impl GetFeedQueryRequestBuilder {
    pub fn filters(mut self, value: WatchlistFiltersCore) -> Self {
        self.filters = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetFeedQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`filters`](GetFeedQueryRequestBuilder::filters)
    pub fn build(self) -> Result<GetFeedQueryRequest, BuildError> {
        Ok(GetFeedQueryRequest {
            filters: self
                .filters
                .ok_or_else(|| BuildError::missing_field("filters"))?,
            cursor: self.cursor,
        })
    }
}
