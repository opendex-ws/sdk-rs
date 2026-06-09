pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenSocials {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discord: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telegram: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub twitter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

impl TokenSocials {
    pub fn builder() -> TokenSocialsBuilder {
        <TokenSocialsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSocialsBuilder {
    discord: Option<String>,
    telegram: Option<String>,
    twitter: Option<String>,
    website: Option<String>,
}

impl TokenSocialsBuilder {
    pub fn discord(mut self, value: impl Into<String>) -> Self {
        self.discord = Some(value.into());
        self
    }

    pub fn telegram(mut self, value: impl Into<String>) -> Self {
        self.telegram = Some(value.into());
        self
    }

    pub fn twitter(mut self, value: impl Into<String>) -> Self {
        self.twitter = Some(value.into());
        self
    }

    pub fn website(mut self, value: impl Into<String>) -> Self {
        self.website = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenSocials`].
    pub fn build(self) -> Result<TokenSocials, BuildError> {
        Ok(TokenSocials {
            discord: self.discord,
            telegram: self.telegram,
            twitter: self.twitter,
            website: self.website,
        })
    }
}
