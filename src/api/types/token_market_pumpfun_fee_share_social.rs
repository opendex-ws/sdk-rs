pub use crate::prelude::*;

/// Social identity for a social fee-share destination.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenMarketPumpfunFeeShareSocial {
    /// Social platform name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    /// Profile image URL.
    #[serde(rename = "profileImageUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_image_url: Option<String>,
    /// Platform user id.
    #[serde(rename = "userId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Platform username.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

impl TokenMarketPumpfunFeeShareSocial {
    pub fn builder() -> TokenMarketPumpfunFeeShareSocialBuilder {
        <TokenMarketPumpfunFeeShareSocialBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketPumpfunFeeShareSocialBuilder {
    platform: Option<String>,
    profile_image_url: Option<String>,
    user_id: Option<String>,
    username: Option<String>,
}

impl TokenMarketPumpfunFeeShareSocialBuilder {
    pub fn platform(mut self, value: impl Into<String>) -> Self {
        self.platform = Some(value.into());
        self
    }

    pub fn profile_image_url(mut self, value: impl Into<String>) -> Self {
        self.profile_image_url = Some(value.into());
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketPumpfunFeeShareSocial`].
    pub fn build(self) -> Result<TokenMarketPumpfunFeeShareSocial, BuildError> {
        Ok(TokenMarketPumpfunFeeShareSocial {
            platform: self.platform,
            profile_image_url: self.profile_image_url,
            user_id: self.user_id,
            username: self.username,
        })
    }
}
