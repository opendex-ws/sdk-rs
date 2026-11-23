pub use crate::prelude::*;

/// Native WebSocket parameters for one integration or one integration caller.
/// REST carries `metaFilter` as JSON text; WebSocket subscriptions carry the
/// same typed predicate array directly.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CustomSignalFeedLivecursorParams {
    #[serde(flatten)]
    pub custom_signal_watchlist_filters_core_fields: CustomSignalWatchlistFiltersCore,
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    #[serde(rename = "metaFilter")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta_filter: Option<Vec<CustomMetaPredicate>>,
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
}

impl CustomSignalFeedLivecursorParams {
    pub fn builder() -> CustomSignalFeedLivecursorParamsBuilder {
        <CustomSignalFeedLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalFeedLivecursorParamsBuilder {
    custom_signal_watchlist_filters_core_fields: Option<CustomSignalWatchlistFiltersCore>,
    end_cursor: Option<String>,
    meta_filter: Option<Vec<CustomMetaPredicate>>,
    start_cursor: Option<String>,
}

impl CustomSignalFeedLivecursorParamsBuilder {
    pub fn custom_signal_watchlist_filters_core_fields(
        mut self,
        value: CustomSignalWatchlistFiltersCore,
    ) -> Self {
        self.custom_signal_watchlist_filters_core_fields = Some(value);
        self
    }

    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn meta_filter(mut self, value: Vec<CustomMetaPredicate>) -> Self {
        self.meta_filter = Some(value);
        self
    }

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalFeedLivecursorParams`].
    /// This method will fail if any of the following fields are not set:
    /// - [`custom_signal_watchlist_filters_core_fields`](CustomSignalFeedLivecursorParamsBuilder::custom_signal_watchlist_filters_core_fields)
    pub fn build(self) -> Result<CustomSignalFeedLivecursorParams, BuildError> {
        Ok(CustomSignalFeedLivecursorParams {
            custom_signal_watchlist_filters_core_fields: self
                .custom_signal_watchlist_filters_core_fields
                .ok_or_else(|| {
                    BuildError::missing_field("custom_signal_watchlist_filters_core_fields")
                })?,
            end_cursor: self.end_cursor,
            meta_filter: self.meta_filter,
            start_cursor: self.start_cursor,
        })
    }
}
