pub use crate::prelude::*;

/// Native WebSocket parameters for the all-integrations feed. Metadata
/// predicates are intentionally absent because the feed spans many schemas.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AllCustomSignalsFeedLivecursorParams {
    #[serde(flatten)]
    pub custom_signal_watchlist_filters_core_fields: CustomSignalWatchlistFiltersCore,
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
}

impl AllCustomSignalsFeedLivecursorParams {
    pub fn builder() -> AllCustomSignalsFeedLivecursorParamsBuilder {
        <AllCustomSignalsFeedLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AllCustomSignalsFeedLivecursorParamsBuilder {
    custom_signal_watchlist_filters_core_fields: Option<CustomSignalWatchlistFiltersCore>,
    end_cursor: Option<String>,
    start_cursor: Option<String>,
}

impl AllCustomSignalsFeedLivecursorParamsBuilder {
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

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AllCustomSignalsFeedLivecursorParams`].
    /// This method will fail if any of the following fields are not set:
    /// - [`custom_signal_watchlist_filters_core_fields`](AllCustomSignalsFeedLivecursorParamsBuilder::custom_signal_watchlist_filters_core_fields)
    pub fn build(self) -> Result<AllCustomSignalsFeedLivecursorParams, BuildError> {
        Ok(AllCustomSignalsFeedLivecursorParams {
            custom_signal_watchlist_filters_core_fields: self
                .custom_signal_watchlist_filters_core_fields
                .ok_or_else(|| {
                    BuildError::missing_field("custom_signal_watchlist_filters_core_fields")
                })?,
            end_cursor: self.end_cursor,
            start_cursor: self.start_cursor,
        })
    }
}
