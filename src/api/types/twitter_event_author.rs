pub use crate::prelude::*;

/// The account that produced the event.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterEventAuthor {
    /// Profile image of the author, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    /// Followers of the author, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followers: Option<i64>,
    /// Handle of the author, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    /// Display name of the author, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Classification tags on the author. The vocabulary is open and the array may be empty.
    pub tags: Vec<String>,
}

impl TwitterEventAuthor {
    pub fn builder() -> TwitterEventAuthorBuilder {
        <TwitterEventAuthorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterEventAuthorBuilder {
    avatar: Option<String>,
    followers: Option<i64>,
    handle: Option<String>,
    name: Option<String>,
    tags: Option<Vec<String>>,
}

impl TwitterEventAuthorBuilder {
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

    /// Consumes the builder and constructs a [`TwitterEventAuthor`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tags`](TwitterEventAuthorBuilder::tags)
    pub fn build(self) -> Result<TwitterEventAuthor, BuildError> {
        Ok(TwitterEventAuthor {
            avatar: self.avatar,
            followers: self.followers,
            handle: self.handle,
            name: self.name,
            tags: self.tags.ok_or_else(|| BuildError::missing_field("tags"))?,
        })
    }
}
