pub use crate::prelude::*;

/// Every link known for a token. Each is omitted when the token has none.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SocialLinks {
    /// The token's Bitbucket.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitbucket: Option<String>,
    /// Description published with the token's links.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The token's Discord server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discord: Option<String>,
    /// The token's Facebook page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facebook: Option<String>,
    /// The token's Farcaster.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub farcaster: Option<String>,
    /// The token's GitHub.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub github: Option<String>,
    /// The token's Instagram.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instagram: Option<String>,
    /// The token's LinkedIn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linkedin: Option<String>,
    /// The token's Medium.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub medium: Option<String>,
    /// The token's subreddit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reddit: Option<String>,
    /// The token's Telegram group or channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telegram: Option<String>,
    /// The token's TikTok.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tiktok: Option<String>,
    /// The token's Twitter account or post.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub twitter: Option<SocialTwitterLink>,
    /// The token's website.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// The token's YouTube channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub youtube: Option<String>,
}

impl SocialLinks {
    pub fn builder() -> SocialLinksBuilder {
        <SocialLinksBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SocialLinksBuilder {
    bitbucket: Option<String>,
    description: Option<String>,
    discord: Option<String>,
    facebook: Option<String>,
    farcaster: Option<String>,
    github: Option<String>,
    instagram: Option<String>,
    linkedin: Option<String>,
    medium: Option<String>,
    reddit: Option<String>,
    telegram: Option<String>,
    tiktok: Option<String>,
    twitter: Option<SocialTwitterLink>,
    website: Option<String>,
    youtube: Option<String>,
}

impl SocialLinksBuilder {
    pub fn bitbucket(mut self, value: impl Into<String>) -> Self {
        self.bitbucket = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn discord(mut self, value: impl Into<String>) -> Self {
        self.discord = Some(value.into());
        self
    }

    pub fn facebook(mut self, value: impl Into<String>) -> Self {
        self.facebook = Some(value.into());
        self
    }

    pub fn farcaster(mut self, value: impl Into<String>) -> Self {
        self.farcaster = Some(value.into());
        self
    }

    pub fn github(mut self, value: impl Into<String>) -> Self {
        self.github = Some(value.into());
        self
    }

    pub fn instagram(mut self, value: impl Into<String>) -> Self {
        self.instagram = Some(value.into());
        self
    }

    pub fn linkedin(mut self, value: impl Into<String>) -> Self {
        self.linkedin = Some(value.into());
        self
    }

    pub fn medium(mut self, value: impl Into<String>) -> Self {
        self.medium = Some(value.into());
        self
    }

    pub fn reddit(mut self, value: impl Into<String>) -> Self {
        self.reddit = Some(value.into());
        self
    }

    pub fn telegram(mut self, value: impl Into<String>) -> Self {
        self.telegram = Some(value.into());
        self
    }

    pub fn tiktok(mut self, value: impl Into<String>) -> Self {
        self.tiktok = Some(value.into());
        self
    }

    pub fn twitter(mut self, value: SocialTwitterLink) -> Self {
        self.twitter = Some(value);
        self
    }

    pub fn website(mut self, value: impl Into<String>) -> Self {
        self.website = Some(value.into());
        self
    }

    pub fn youtube(mut self, value: impl Into<String>) -> Self {
        self.youtube = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SocialLinks`].
    pub fn build(self) -> Result<SocialLinks, BuildError> {
        Ok(SocialLinks {
            bitbucket: self.bitbucket,
            description: self.description,
            discord: self.discord,
            facebook: self.facebook,
            farcaster: self.farcaster,
            github: self.github,
            instagram: self.instagram,
            linkedin: self.linkedin,
            medium: self.medium,
            reddit: self.reddit,
            telegram: self.telegram,
            tiktok: self.tiktok,
            twitter: self.twitter,
            website: self.website,
            youtube: self.youtube,
        })
    }
}
