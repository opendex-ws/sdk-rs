pub use crate::prelude::*;

/// Directory entry for a tracked X author, including profile information, classification tags, subscriber count, and the caller's subscription status.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterAuthor {
    /// Profile image of the author, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    /// Followers of the author, or `null` when unavailable. Authors without a count are listed last.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followers: Option<i64>,
    /// X handle of the author.
    pub handle: String,
    /// Numeric identifier of the X author.
    pub id: i64,
    /// Display name of the author, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Whether the authenticated caller is subscribed to this author; `false` for anonymous reads.
    pub subscribed: bool,
    /// The current platform-wide number of users subscribed to this author.
    #[serde(rename = "subscriptionCount")]
    pub subscription_count: i64,
    /// Classification tags on the author. A tag filter matches an author carrying any requested tag.
    pub tags: Vec<String>,
}

impl TwitterAuthor {
    pub fn builder() -> TwitterAuthorBuilder {
        <TwitterAuthorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterAuthorBuilder {
    avatar: Option<String>,
    followers: Option<i64>,
    handle: Option<String>,
    id: Option<i64>,
    name: Option<String>,
    subscribed: Option<bool>,
    subscription_count: Option<i64>,
    tags: Option<Vec<String>>,
}

impl TwitterAuthorBuilder {
    pub fn avatar(mut self, value: impl Into<String>) -> Self {
        self.avatar = Some(value.into());
        self
    }

    pub fn followers(mut self, value: i64) -> Self {
        self.followers = Some(value);
        self
    }

    pub fn handle(mut self, value: impl Into<String>) -> Self {
        self.handle = Some(value.into());
        self
    }

    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn subscribed(mut self, value: bool) -> Self {
        self.subscribed = Some(value);
        self
    }

    pub fn subscription_count(mut self, value: i64) -> Self {
        self.subscription_count = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TwitterAuthor`].
    /// This method will fail if any of the following fields are not set:
    /// - [`handle`](TwitterAuthorBuilder::handle)
    /// - [`id`](TwitterAuthorBuilder::id)
    /// - [`subscribed`](TwitterAuthorBuilder::subscribed)
    /// - [`subscription_count`](TwitterAuthorBuilder::subscription_count)
    /// - [`tags`](TwitterAuthorBuilder::tags)
    pub fn build(self) -> Result<TwitterAuthor, BuildError> {
        Ok(TwitterAuthor {
            avatar: self.avatar,
            followers: self.followers,
            handle: self
                .handle
                .ok_or_else(|| BuildError::missing_field("handle"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name,
            subscribed: self
                .subscribed
                .ok_or_else(|| BuildError::missing_field("subscribed"))?,
            subscription_count: self
                .subscription_count
                .ok_or_else(|| BuildError::missing_field("subscription_count"))?,
            tags: self.tags.ok_or_else(|| BuildError::missing_field("tags"))?,
        })
    }
}
