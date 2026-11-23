pub use crate::prelude::*;

/// A Twitter profile.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SocialProfile {
    /// The account's bio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// How many accounts follow this one.
    #[serde(rename = "followersCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followers_count: Option<i64>,
    /// How many accounts this one follows.
    #[serde(rename = "followingCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub following_count: Option<i64>,
    /// Whether the account has Twitter Blue.
    #[serde(rename = "isBlueVerified")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_blue_verified: Option<bool>,
    /// When the account was created.
    #[serde(rename = "joinedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joined_at: Option<ReadableTimestamp>,
    /// The account's display name.
    pub name: String,
    /// The account's banner image.
    #[serde(rename = "profileBannerUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_banner_url: Option<String>,
    /// The account's avatar.
    #[serde(rename = "profileImageUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_image_url: Option<String>,
    /// Location shown on the account.
    #[serde(rename = "profileLocation")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_location: Option<String>,
    /// The account's handle, without the `@`.
    #[serde(rename = "screenName")]
    pub screen_name: String,
    /// Twitter's own identifier for the account.
    #[serde(rename = "userId")]
    pub user_id: String,
    /// The kind of verification the account holds.
    #[serde(rename = "verifiedType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified_type: Option<String>,
}

impl SocialProfile {
    pub fn builder() -> SocialProfileBuilder {
        <SocialProfileBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SocialProfileBuilder {
    description: Option<String>,
    followers_count: Option<i64>,
    following_count: Option<i64>,
    is_blue_verified: Option<bool>,
    joined_at: Option<ReadableTimestamp>,
    name: Option<String>,
    profile_banner_url: Option<String>,
    profile_image_url: Option<String>,
    profile_location: Option<String>,
    screen_name: Option<String>,
    user_id: Option<String>,
    verified_type: Option<String>,
}

impl SocialProfileBuilder {
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn followers_count(mut self, value: i64) -> Self {
        self.followers_count = Some(value);
        self
    }

    pub fn following_count(mut self, value: i64) -> Self {
        self.following_count = Some(value);
        self
    }

    pub fn is_blue_verified(mut self, value: bool) -> Self {
        self.is_blue_verified = Some(value);
        self
    }

    pub fn joined_at(mut self, value: ReadableTimestamp) -> Self {
        self.joined_at = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn profile_banner_url(mut self, value: impl Into<String>) -> Self {
        self.profile_banner_url = Some(value.into());
        self
    }

    pub fn profile_image_url(mut self, value: impl Into<String>) -> Self {
        self.profile_image_url = Some(value.into());
        self
    }

    pub fn profile_location(mut self, value: impl Into<String>) -> Self {
        self.profile_location = Some(value.into());
        self
    }

    pub fn screen_name(mut self, value: impl Into<String>) -> Self {
        self.screen_name = Some(value.into());
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn verified_type(mut self, value: impl Into<String>) -> Self {
        self.verified_type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SocialProfile`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](SocialProfileBuilder::name)
    /// - [`screen_name`](SocialProfileBuilder::screen_name)
    /// - [`user_id`](SocialProfileBuilder::user_id)
    pub fn build(self) -> Result<SocialProfile, BuildError> {
        Ok(SocialProfile {
            description: self.description,
            followers_count: self.followers_count,
            following_count: self.following_count,
            is_blue_verified: self.is_blue_verified,
            joined_at: self.joined_at,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            profile_banner_url: self.profile_banner_url,
            profile_image_url: self.profile_image_url,
            profile_location: self.profile_location,
            screen_name: self
                .screen_name
                .ok_or_else(|| BuildError::missing_field("screen_name"))?,
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
            verified_type: self.verified_type,
        })
    }
}
