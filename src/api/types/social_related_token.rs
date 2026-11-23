pub use crate::prelude::*;

/// A token referenced by the community feed.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SocialRelatedToken {
    /// Name of the token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Ticker symbol of the token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    /// Address of the token. Look it up for current market data.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
}

impl SocialRelatedToken {
    pub fn builder() -> SocialRelatedTokenBuilder {
        <SocialRelatedTokenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SocialRelatedTokenBuilder {
    name: Option<String>,
    symbol: Option<String>,
    token_address: Option<String>,
}

impl SocialRelatedTokenBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn symbol(mut self, value: impl Into<String>) -> Self {
        self.symbol = Some(value.into());
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SocialRelatedToken`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_address`](SocialRelatedTokenBuilder::token_address)
    pub fn build(self) -> Result<SocialRelatedToken, BuildError> {
        Ok(SocialRelatedToken {
            name: self.name,
            symbol: self.symbol,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
        })
    }
}
