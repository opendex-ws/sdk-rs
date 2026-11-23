pub use crate::prelude::*;

/// A referenced tweet (reply / retweet / quote chain). Nests one further
/// level for quoted tweets inside replies or retweets.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TwitterEventReference {
    /// Profile image of the referenced post's author, or `null` when unavailable.
    #[serde(rename = "authorAvatar")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_avatar: Option<String>,
    /// Followers of the referenced post's author, or `null` when unavailable.
    #[serde(rename = "authorFollowers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_followers: Option<i64>,
    /// Handle of the referenced post's author, or `null` when unavailable.
    #[serde(rename = "authorHandle")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_handle: Option<String>,
    /// Display name of the referenced post's author, or `null` when unavailable.
    #[serde(rename = "authorName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_name: Option<String>,
    /// Media attached to the referenced post. Empty when there is none.
    pub media: Vec<TwitterMediaItem>,
    /// Post the referenced post itself refers to, or `null` when there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<TwitterReference>,
    /// Text of the referenced post, or `null` when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Identifier of the referenced post, or `null` when unavailable.
    #[serde(rename = "tweetId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tweet_id: Option<String>,
    /// How the referenced post relates to this event, such as `REPLIED_TO` or `QUOTED`. An absent relationship is an empty string.
    pub r#type: TwitterReferenceType,
}

impl TwitterEventReference {
    pub fn builder() -> TwitterEventReferenceBuilder {
        <TwitterEventReferenceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterEventReferenceBuilder {
    author_avatar: Option<String>,
    author_followers: Option<i64>,
    author_handle: Option<String>,
    author_name: Option<String>,
    media: Option<Vec<TwitterMediaItem>>,
    reference: Option<TwitterReference>,
    text: Option<String>,
    tweet_id: Option<String>,
    r#type: Option<TwitterReferenceType>,
}

impl TwitterEventReferenceBuilder {
    pub fn author_avatar(mut self, value: impl Into<String>) -> Self {
        self.author_avatar = Some(value.into());
        self
    }

    pub fn author_followers(mut self, value: i64) -> Self {
        self.author_followers = Some(value);
        self
    }

    pub fn author_handle(mut self, value: impl Into<String>) -> Self {
        self.author_handle = Some(value.into());
        self
    }

    pub fn author_name(mut self, value: impl Into<String>) -> Self {
        self.author_name = Some(value.into());
        self
    }

    pub fn media(mut self, value: Vec<TwitterMediaItem>) -> Self {
        self.media = Some(value);
        self
    }

    pub fn reference(mut self, value: TwitterReference) -> Self {
        self.reference = Some(value);
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    pub fn tweet_id(mut self, value: impl Into<String>) -> Self {
        self.tweet_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: TwitterReferenceType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TwitterEventReference`].
    /// This method will fail if any of the following fields are not set:
    /// - [`media`](TwitterEventReferenceBuilder::media)
    /// - [`r#type`](TwitterEventReferenceBuilder::r#type)
    pub fn build(self) -> Result<TwitterEventReference, BuildError> {
        Ok(TwitterEventReference {
            author_avatar: self.author_avatar,
            author_followers: self.author_followers,
            author_handle: self.author_handle,
            author_name: self.author_name,
            media: self
                .media
                .ok_or_else(|| BuildError::missing_field("media"))?,
            reference: self.reference,
            text: self.text,
            tweet_id: self.tweet_id,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
