pub use crate::prelude::*;

/// Account profile and follower statistics associated with a follow or unfollow event.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterFollowTarget {
    /// Avatar value for the target account, returned unchanged, including an empty string. Missing or `null` values are returned as `null`; the value is not validated as a URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    /// Banner value for the target account, returned unchanged, including an empty string. Missing or `null` values are returned as `null`; the value is not validated as a URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner: Option<String>,
    /// Biography text for the target account, returned unchanged, including an empty string. Missing or `null` values are returned as `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
    /// Number of followers for the target account, or `null` when unavailable. Absent, `null`, or invalid values are returned as `null`; numeric strings and numeric values are converted to integers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followers: Option<i64>,
    /// Number of accounts followed by the target account, or `null` when unavailable. Absent, `null`, or invalid values are returned as `null`; numeric strings and numeric values are converted to integers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub following: Option<i64>,
    /// Account handle for the target account, returned unchanged and without normalization, including an empty string. Missing or `null` values are returned as `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    /// Displayed name for the target account, returned unchanged, including an empty string. Missing or `null` values are returned as `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl TwitterFollowTarget {
    pub fn builder() -> TwitterFollowTargetBuilder {
        <TwitterFollowTargetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterFollowTargetBuilder {
    avatar: Option<String>,
    banner: Option<String>,
    bio: Option<String>,
    followers: Option<i64>,
    following: Option<i64>,
    handle: Option<String>,
    name: Option<String>,
}

impl TwitterFollowTargetBuilder {
    pub fn avatar(mut self, value: impl Into<String>) -> Self {
        self.avatar = Some(value.into());
        self
    }

    pub fn banner(mut self, value: impl Into<String>) -> Self {
        self.banner = Some(value.into());
        self
    }

    pub fn bio(mut self, value: impl Into<String>) -> Self {
        self.bio = Some(value.into());
        self
    }

    pub fn followers(mut self, value: i64) -> Self {
        self.followers = Some(value);
        self
    }

    pub fn following(mut self, value: i64) -> Self {
        self.following = Some(value);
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

    /// Consumes the builder and constructs a [`TwitterFollowTarget`].
    pub fn build(self) -> Result<TwitterFollowTarget, BuildError> {
        Ok(TwitterFollowTarget {
            avatar: self.avatar,
            banner: self.banner,
            bio: self.bio,
            followers: self.followers,
            following: self.following,
            handle: self.handle,
            name: self.name,
        })
    }
}
