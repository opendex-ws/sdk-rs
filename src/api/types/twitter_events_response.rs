pub use crate::prelude::*;

/// A page of Twitter events ordered newest first, with an opaque cursor identifying the current page position and an optional `nextCursor` for requesting the following page.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TwitterEventsResponse {
    #[serde(flatten)]
    pub twitter_events_pagination_fields: TwitterEventsPagination,
    /// Events on this page, newest first, at most 20.
    pub events: Vec<TwitterEvent>,
}

impl TwitterEventsResponse {
    pub fn builder() -> TwitterEventsResponseBuilder {
        <TwitterEventsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterEventsResponseBuilder {
    twitter_events_pagination_fields: Option<TwitterEventsPagination>,
    events: Option<Vec<TwitterEvent>>,
}

impl TwitterEventsResponseBuilder {
    pub fn twitter_events_pagination_fields(mut self, value: TwitterEventsPagination) -> Self {
        self.twitter_events_pagination_fields = Some(value);
        self
    }

    pub fn events(mut self, value: Vec<TwitterEvent>) -> Self {
        self.events = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TwitterEventsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`twitter_events_pagination_fields`](TwitterEventsResponseBuilder::twitter_events_pagination_fields)
    /// - [`events`](TwitterEventsResponseBuilder::events)
    pub fn build(self) -> Result<TwitterEventsResponse, BuildError> {
        Ok(TwitterEventsResponse {
            twitter_events_pagination_fields: self
                .twitter_events_pagination_fields
                .ok_or_else(|| BuildError::missing_field("twitter_events_pagination_fields"))?,
            events: self
                .events
                .ok_or_else(|| BuildError::missing_field("events"))?,
        })
    }
}
