pub use crate::prelude::*;

/// Optional filters for events delivered on the `twitter:feed` and authenticated `twitter:personal` WebSocket topics. Omit a field to leave that criterion unrestricted; present fields must have non-`null` values.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterFeedFilterParams {
    /// Keep only events with one of these actions. Send an array or a comma-separated string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<String>>,
    /// Keep only events from this author handle. A leading `@` is ignored.
    #[serde(rename = "authorHandle")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_handle: Option<String>,
    /// Keep only events from this tracked author, listed by `/v2/twitter/authors`. An ID that does not resolve matches nothing.
    #[serde(rename = "authorId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_id: Option<i64>,
    /// Keep only events whose author has at least this many followers. An unknown count counts as 0.
    #[serde(rename = "minFollowers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_followers: Option<i64>,
    /// Keep only events that name a token contract address on a supported chain.
    #[serde(rename = "onlyCa")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_ca: Option<bool>,
    /// Keep only events matching this term. `searchMode` decides what is searched. A leading `$` or `@` is ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// What `search` looks at: `TOKEN` for symbols and contract addresses, `KEYWORD` for author and post text, or `BOTH`. Defaults to `BOTH`.
    #[serde(rename = "searchMode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_mode: Option<String>,
    /// Keep only events whose author carries one of these tags, such as `kol` or `founder`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

impl TwitterFeedFilterParams {
    pub fn builder() -> TwitterFeedFilterParamsBuilder {
        <TwitterFeedFilterParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterFeedFilterParamsBuilder {
    actions: Option<Vec<String>>,
    author_handle: Option<String>,
    author_id: Option<i64>,
    min_followers: Option<i64>,
    only_ca: Option<bool>,
    search: Option<String>,
    search_mode: Option<String>,
    tags: Option<Vec<String>>,
}

impl TwitterFeedFilterParamsBuilder {
    pub fn actions(mut self, value: Vec<String>) -> Self {
        self.actions = Some(value);
        self
    }

    pub fn author_handle(mut self, value: impl Into<String>) -> Self {
        self.author_handle = Some(value.into());
        self
    }

    pub fn author_id(mut self, value: i64) -> Self {
        self.author_id = Some(value);
        self
    }

    pub fn min_followers(mut self, value: i64) -> Self {
        self.min_followers = Some(value);
        self
    }

    pub fn only_ca(mut self, value: bool) -> Self {
        self.only_ca = Some(value);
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

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TwitterFeedFilterParams`].
    pub fn build(self) -> Result<TwitterFeedFilterParams, BuildError> {
        Ok(TwitterFeedFilterParams {
            actions: self.actions,
            author_handle: self.author_handle,
            author_id: self.author_id,
            min_followers: self.min_followers,
            only_ca: self.only_ca,
            search: self.search,
            search_mode: self.search_mode,
            tags: self.tags,
        })
    }
}
