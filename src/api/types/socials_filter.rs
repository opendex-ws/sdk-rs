pub use crate::prelude::*;

/// Filter tokens by whether they have social media links. Set to `true` to require the link exists.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SocialsFilter {
    /// Token has at least one social link (website, twitter, telegram, or discord).
    #[serde(rename = "hasAnySocial")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_any_social: Option<bool>,
    /// Token has a Discord link.
    #[serde(rename = "hasDiscord")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_discord: Option<bool>,
    /// Token has a Telegram group link.
    #[serde(rename = "hasTelegram")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_telegram: Option<bool>,
    /// Token has a Twitter/X link.
    #[serde(rename = "hasTwitter")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_twitter: Option<bool>,
    /// Token has a website URL.
    #[serde(rename = "hasWebsite")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_website: Option<bool>,
}

impl SocialsFilter {
    pub fn builder() -> SocialsFilterBuilder {
        <SocialsFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SocialsFilterBuilder {
    has_any_social: Option<bool>,
    has_discord: Option<bool>,
    has_telegram: Option<bool>,
    has_twitter: Option<bool>,
    has_website: Option<bool>,
}

impl SocialsFilterBuilder {
    pub fn has_any_social(mut self, value: bool) -> Self {
        self.has_any_social = Some(value);
        self
    }

    pub fn has_discord(mut self, value: bool) -> Self {
        self.has_discord = Some(value);
        self
    }

    pub fn has_telegram(mut self, value: bool) -> Self {
        self.has_telegram = Some(value);
        self
    }

    pub fn has_twitter(mut self, value: bool) -> Self {
        self.has_twitter = Some(value);
        self
    }

    pub fn has_website(mut self, value: bool) -> Self {
        self.has_website = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SocialsFilter`].
    pub fn build(self) -> Result<SocialsFilter, BuildError> {
        Ok(SocialsFilter {
            has_any_social: self.has_any_social,
            has_discord: self.has_discord,
            has_telegram: self.has_telegram,
            has_twitter: self.has_twitter,
            has_website: self.has_website,
        })
    }
}
