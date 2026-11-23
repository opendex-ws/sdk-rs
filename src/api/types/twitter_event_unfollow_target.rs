pub use crate::prelude::*;

/// Populated for both `FOLLOW` and `UNFOLLOW` actions.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterEventUnfollowTarget {
    /// Profile image of the target account, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    /// Banner image of the target account, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner: Option<String>,
    /// Bio of the target account, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
    /// Followers of the target account, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followers: Option<i64>,
    /// Accounts the target account follows, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub following: Option<i64>,
    /// Handle of the target account, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    /// Display name of the target account, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl TwitterEventUnfollowTarget {
    pub fn builder() -> TwitterEventUnfollowTargetBuilder {
        <TwitterEventUnfollowTargetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterEventUnfollowTargetBuilder {
    avatar: Option<String>,
    banner: Option<String>,
    bio: Option<String>,
    followers: Option<i64>,
    following: Option<i64>,
    handle: Option<String>,
    name: Option<String>,
}

impl TwitterEventUnfollowTargetBuilder {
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

    /// Consumes the builder and constructs a [`TwitterEventUnfollowTarget`].
    pub fn build(self) -> Result<TwitterEventUnfollowTarget, BuildError> {
        Ok(TwitterEventUnfollowTarget {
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
