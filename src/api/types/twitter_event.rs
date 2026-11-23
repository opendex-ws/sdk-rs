pub use crate::prelude::*;

/// A Twitter activity event, such as a tweet, reply, repost, profile change, follow, or unfollow. REST responses contain persisted events; live WebSocket frames may be emitted before the event receives a persistent identifier.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TwitterEvent {
    /// What the author did, such as `TWEET`, `REPLY`, or `FOLLOW`. Unknown upstream values pass through as strings.
    pub action: TwitterAction,
    /// Seconds elapsed since `timestamp` when the response was built. Future timestamps report 0.
    #[serde(rename = "ageSeconds")]
    pub age_seconds: i64,
    /// The account that produced the event.
    pub author: TwitterEventAuthor,
    /// Avatar before and after a `PHOTO` event. `null` for any other event.
    #[serde(rename = "avatarChange")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_change: Option<TwitterEventAvatarChange>,
    /// Bio before and after a `DESCRIPTION` event. `null` for any other event.
    #[serde(rename = "bioChange")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bio_change: Option<TwitterEventBioChange>,
    /// Text and media of the post.
    pub content: TwitterEventContent,
    /// Identifier of the event. `0` on live WebSocket frames, which are sent before the event is stored.
    pub id: i64,
    /// Action underneath a derived event, such as the post a `PIN` refers to. `null` when there is none.
    #[serde(rename = "originalAction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_action: Option<TwitterAction>,
    /// The post this event replies to, reposts, or quotes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<TwitterEventReference>,
    /// When the event happened, as Unix epoch milliseconds.
    pub timestamp: i64,
    /// When the event happened, as an ISO 8601 timestamp string.
    #[serde(rename = "timestampStr")]
    pub timestamp_str: String,
    /// Token mentioned in the event. `null` when there is none, or when its chain is not supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<TwitterTokenRef>,
    /// Whether the token was named by contract address (`CA`) or by symbol (`SYMBOL`). Can be set even when `token` is `null`.
    #[serde(rename = "tokenType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_type: Option<TwitterTokenType>,
    /// Identifier of the post this event is about, or `null` when there is none.
    #[serde(rename = "tweetId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tweet_id: Option<String>,
    /// Account followed or unfollowed, for `FOLLOW` and `UNFOLLOW` events.
    #[serde(rename = "unfollowTarget")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unfollow_target: Option<TwitterEventUnfollowTarget>,
}

impl TwitterEvent {
    pub fn builder() -> TwitterEventBuilder {
        <TwitterEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterEventBuilder {
    action: Option<TwitterAction>,
    age_seconds: Option<i64>,
    author: Option<TwitterEventAuthor>,
    avatar_change: Option<TwitterEventAvatarChange>,
    bio_change: Option<TwitterEventBioChange>,
    content: Option<TwitterEventContent>,
    id: Option<i64>,
    original_action: Option<TwitterAction>,
    reference: Option<TwitterEventReference>,
    timestamp: Option<i64>,
    timestamp_str: Option<String>,
    token: Option<TwitterTokenRef>,
    token_type: Option<TwitterTokenType>,
    tweet_id: Option<String>,
    unfollow_target: Option<TwitterEventUnfollowTarget>,
}

impl TwitterEventBuilder {
    pub fn action(mut self, value: TwitterAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn age_seconds(mut self, value: i64) -> Self {
        self.age_seconds = Some(value);
        self
    }

    pub fn author(mut self, value: TwitterEventAuthor) -> Self {
        self.author = Some(value);
        self
    }

    pub fn avatar_change(mut self, value: TwitterEventAvatarChange) -> Self {
        self.avatar_change = Some(value);
        self
    }

    pub fn bio_change(mut self, value: TwitterEventBioChange) -> Self {
        self.bio_change = Some(value);
        self
    }

    pub fn content(mut self, value: TwitterEventContent) -> Self {
        self.content = Some(value);
        self
    }

    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn original_action(mut self, value: TwitterAction) -> Self {
        self.original_action = Some(value);
        self
    }

    pub fn reference(mut self, value: TwitterEventReference) -> Self {
        self.reference = Some(value);
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.timestamp_str = Some(value.into());
        self
    }

    pub fn token(mut self, value: TwitterTokenRef) -> Self {
        self.token = Some(value);
        self
    }

    pub fn token_type(mut self, value: TwitterTokenType) -> Self {
        self.token_type = Some(value);
        self
    }

    pub fn tweet_id(mut self, value: impl Into<String>) -> Self {
        self.tweet_id = Some(value.into());
        self
    }

    pub fn unfollow_target(mut self, value: TwitterEventUnfollowTarget) -> Self {
        self.unfollow_target = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TwitterEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](TwitterEventBuilder::action)
    /// - [`age_seconds`](TwitterEventBuilder::age_seconds)
    /// - [`author`](TwitterEventBuilder::author)
    /// - [`content`](TwitterEventBuilder::content)
    /// - [`id`](TwitterEventBuilder::id)
    /// - [`timestamp`](TwitterEventBuilder::timestamp)
    /// - [`timestamp_str`](TwitterEventBuilder::timestamp_str)
    pub fn build(self) -> Result<TwitterEvent, BuildError> {
        Ok(TwitterEvent {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            age_seconds: self
                .age_seconds
                .ok_or_else(|| BuildError::missing_field("age_seconds"))?,
            author: self
                .author
                .ok_or_else(|| BuildError::missing_field("author"))?,
            avatar_change: self.avatar_change,
            bio_change: self.bio_change,
            content: self
                .content
                .ok_or_else(|| BuildError::missing_field("content"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            original_action: self.original_action,
            reference: self.reference,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            timestamp_str: self
                .timestamp_str
                .ok_or_else(|| BuildError::missing_field("timestamp_str"))?,
            token: self.token,
            token_type: self.token_type,
            tweet_id: self.tweet_id,
            unfollow_target: self.unfollow_target,
        })
    }
}
