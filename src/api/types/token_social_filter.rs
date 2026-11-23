pub use crate::prelude::*;

/// Optional filters for a token's website, Twitter/X, Telegram, Discord, social links, or DexScreener paid-listing status.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenSocialFilter {
    /// Set `true` to require a paid DEX Screener listing.
    #[serde(rename = "dexScreenerPaid")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dex_screener_paid: Option<bool>,
    /// Set `true` to require at least one website, Twitter/X, Telegram, or Discord link.
    #[serde(rename = "hasAnySocial")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_any_social: Option<bool>,
    /// Set `true` to require a Discord link.
    #[serde(rename = "hasDiscord")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_discord: Option<bool>,
    /// Set `true` to require a Telegram link.
    #[serde(rename = "hasTelegram")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_telegram: Option<bool>,
    /// Set `true` to require a Twitter/X link.
    #[serde(rename = "hasTwitter")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_twitter: Option<bool>,
    /// Set `true` to require a website link.
    #[serde(rename = "hasWebsite")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_website: Option<bool>,
}

impl TokenSocialFilter {
    pub fn builder() -> TokenSocialFilterBuilder {
        <TokenSocialFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSocialFilterBuilder {
    dex_screener_paid: Option<bool>,
    has_any_social: Option<bool>,
    has_discord: Option<bool>,
    has_telegram: Option<bool>,
    has_twitter: Option<bool>,
    has_website: Option<bool>,
}

impl TokenSocialFilterBuilder {
    pub fn dex_screener_paid(mut self, value: bool) -> Self {
        self.dex_screener_paid = Some(value);
        self
    }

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

    /// Consumes the builder and constructs a [`TokenSocialFilter`].
    pub fn build(self) -> Result<TokenSocialFilter, BuildError> {
        Ok(TokenSocialFilter {
            dex_screener_paid: self.dex_screener_paid,
            has_any_social: self.has_any_social,
            has_discord: self.has_discord,
            has_telegram: self.has_telegram,
            has_twitter: self.has_twitter,
            has_website: self.has_website,
        })
    }
}
