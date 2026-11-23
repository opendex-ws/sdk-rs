pub use crate::prelude::*;

/// Query parameters for twitter_events
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterEventsQueryRequest {
    /// Cursor from a previous page. Omit it for the first page. Each page holds 20 events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Only return events by this author. Omit it to include every author.
    #[serde(rename = "authorId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_id: Option<i64>,
    /// Only return events by the author with this handle, matched case-insensitively. Omit it to include every author.
    #[serde(rename = "authorHandle")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_handle: Option<String>,
    /// Only return events with these actions, such as `TWEET` or `REPLY`. Omit it to include every action.
    pub actions: Vec<Option<String>>,
    /// Only events whose author carries one of these tags.
    pub tags: Vec<Option<String>>,
    /// Whether to return only events that name a token contract address. Defaults to `false`.
    #[serde(rename = "onlyCa")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_ca: Option<bool>,
    /// Inclusive minimum follower count. Unknown counts as zero.
    #[serde(rename = "minFollowers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_followers: Option<i64>,
    /// Text to search for. A leading `$` or `@` is ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// Which fields `search` looks at. Defaults to `BOTH`.
    #[serde(rename = "searchMode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_mode: Option<String>,
}

impl TwitterEventsQueryRequest {
    pub fn builder() -> TwitterEventsQueryRequestBuilder {
        <TwitterEventsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterEventsQueryRequestBuilder {
    cursor: Option<String>,
    author_id: Option<i64>,
    author_handle: Option<String>,
    actions: Option<Vec<Option<String>>>,
    tags: Option<Vec<Option<String>>>,
    only_ca: Option<bool>,
    min_followers: Option<i64>,
    search: Option<String>,
    search_mode: Option<String>,
}

impl TwitterEventsQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn author_id(mut self, value: i64) -> Self {
        self.author_id = Some(value);
        self
    }

    pub fn author_handle(mut self, value: impl Into<String>) -> Self {
        self.author_handle = Some(value.into());
        self
    }

    pub fn actions(mut self, value: Vec<Option<String>>) -> Self {
        self.actions = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<Option<String>>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn only_ca(mut self, value: bool) -> Self {
        self.only_ca = Some(value);
        self
    }

    pub fn min_followers(mut self, value: i64) -> Self {
        self.min_followers = Some(value);
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    pub fn search_mode(mut self, value: impl Into<String>) -> Self {
        self.search_mode = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TwitterEventsQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`actions`](TwitterEventsQueryRequestBuilder::actions)
    /// - [`tags`](TwitterEventsQueryRequestBuilder::tags)
    pub fn build(self) -> Result<TwitterEventsQueryRequest, BuildError> {
        Ok(TwitterEventsQueryRequest {
            cursor: self.cursor,
            author_id: self.author_id,
            author_handle: self.author_handle,
            actions: self
                .actions
                .ok_or_else(|| BuildError::missing_field("actions"))?,
            tags: self.tags.ok_or_else(|| BuildError::missing_field("tags"))?,
            only_ca: self.only_ca,
            min_followers: self.min_followers,
            search: self.search,
            search_mode: self.search_mode,
        })
    }
}
