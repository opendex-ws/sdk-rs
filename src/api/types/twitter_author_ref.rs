pub use crate::prelude::*;

/// Compact reference to an X author. Identity fields may be `null` when unavailable; `tags` is always returned as an array and may be empty.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterAuthorRef {
    /// URL of the author's X profile image, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    /// Reported follower count for the author, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followers: Option<i64>,
    /// The author's X handle, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    /// The author's X display name, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Classification tags assigned to the author. The array defaults to empty when no tags are present, and its vocabulary is open-ended rather than limited to a fixed set.
    pub tags: Vec<String>,
}

impl TwitterAuthorRef {
    pub fn builder() -> TwitterAuthorRefBuilder {
        <TwitterAuthorRefBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterAuthorRefBuilder {
    avatar: Option<String>,
    followers: Option<i64>,
    handle: Option<String>,
    name: Option<String>,
    tags: Option<Vec<String>>,
}

impl TwitterAuthorRefBuilder {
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

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TwitterAuthorRef`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tags`](TwitterAuthorRefBuilder::tags)
    pub fn build(self) -> Result<TwitterAuthorRef, BuildError> {
        Ok(TwitterAuthorRef {
            avatar: self.avatar,
            followers: self.followers,
            handle: self.handle,
            name: self.name,
            tags: self.tags.ok_or_else(|| BuildError::missing_field("tags"))?,
        })
    }
}
