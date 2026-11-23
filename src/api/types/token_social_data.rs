pub use crate::prelude::*;

/// Social links and profile data for a token.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenSocialData {
    /// AI-written summary of the token, in English.
    #[serde(rename = "aiNarrative")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_narrative: Option<String>,
    /// Banner image for the token.
    #[serde(rename = "bannerUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner_url: Option<String>,
    /// The token's Twitter community.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub community: Option<SocialCommunity>,
    /// Signals about the token's creator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev: Option<SocialDevSignals>,
    /// Links for the token, merged from every source that has them.
    pub links: SocialLinks,
    /// The token's own Twitter profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<SocialProfile>,
    /// Other tokens that share this token's Twitter community.
    #[serde(rename = "twitterCommunities")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub twitter_communities: Option<SocialTwitterCommunities>,
}

impl TokenSocialData {
    pub fn builder() -> TokenSocialDataBuilder {
        <TokenSocialDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSocialDataBuilder {
    ai_narrative: Option<String>,
    banner_url: Option<String>,
    community: Option<SocialCommunity>,
    dev: Option<SocialDevSignals>,
    links: Option<SocialLinks>,
    profile: Option<SocialProfile>,
    twitter_communities: Option<SocialTwitterCommunities>,
}

impl TokenSocialDataBuilder {
    pub fn ai_narrative(mut self, value: impl Into<String>) -> Self {
        self.ai_narrative = Some(value.into());
        self
    }

    pub fn banner_url(mut self, value: impl Into<String>) -> Self {
        self.banner_url = Some(value.into());
        self
    }

    pub fn community(mut self, value: SocialCommunity) -> Self {
        self.community = Some(value);
        self
    }

    pub fn dev(mut self, value: SocialDevSignals) -> Self {
        self.dev = Some(value);
        self
    }

    pub fn links(mut self, value: SocialLinks) -> Self {
        self.links = Some(value);
        self
    }

    pub fn profile(mut self, value: SocialProfile) -> Self {
        self.profile = Some(value);
        self
    }

    pub fn twitter_communities(mut self, value: SocialTwitterCommunities) -> Self {
        self.twitter_communities = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSocialData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`links`](TokenSocialDataBuilder::links)
    pub fn build(self) -> Result<TokenSocialData, BuildError> {
        Ok(TokenSocialData {
            ai_narrative: self.ai_narrative,
            banner_url: self.banner_url,
            community: self.community,
            dev: self.dev,
            links: self
                .links
                .ok_or_else(|| BuildError::missing_field("links"))?,
            profile: self.profile,
            twitter_communities: self.twitter_communities,
        })
    }
}
