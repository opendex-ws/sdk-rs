pub use crate::prelude::*;

/// A saved favourite token identified by its chain-specific identity, with current price and market capitalization in USD and chain-native or quote-token units, plus 24-hour trading volume in USD.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserFavouriteToken {
    #[serde(flatten)]
    pub token_market_valuation_fields: TokenMarketValuation,
    /// Identity of the favourited token.
    pub token: TokenIdentity,
    /// Trading volume over the last 24 hours, in USD. Reports 0 when the token has no pair.
    #[serde(rename = "volume24hUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub volume24h_usd: f64,
    /// Exact decimal string for `volume24hUsd`.
    #[serde(rename = "volume24hUsdStr")]
    pub volume24h_usd_str: String,
}

impl UserFavouriteToken {
    pub fn builder() -> UserFavouriteTokenBuilder {
        <UserFavouriteTokenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserFavouriteTokenBuilder {
    token_market_valuation_fields: Option<TokenMarketValuation>,
    token: Option<TokenIdentity>,
    volume24h_usd: Option<f64>,
    volume24h_usd_str: Option<String>,
}

impl UserFavouriteTokenBuilder {
    pub fn token_market_valuation_fields(mut self, value: TokenMarketValuation) -> Self {
        self.token_market_valuation_fields = Some(value);
        self
    }

    pub fn token(mut self, value: TokenIdentity) -> Self {
        self.token = Some(value);
        self
    }

    pub fn volume24h_usd(mut self, value: f64) -> Self {
        self.volume24h_usd = Some(value);
        self
    }

    pub fn volume24h_usd_str(mut self, value: impl Into<String>) -> Self {
        self.volume24h_usd_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UserFavouriteToken`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_market_valuation_fields`](UserFavouriteTokenBuilder::token_market_valuation_fields)
    /// - [`token`](UserFavouriteTokenBuilder::token)
    /// - [`volume24h_usd`](UserFavouriteTokenBuilder::volume24h_usd)
    /// - [`volume24h_usd_str`](UserFavouriteTokenBuilder::volume24h_usd_str)
    pub fn build(self) -> Result<UserFavouriteToken, BuildError> {
        Ok(UserFavouriteToken {
            token_market_valuation_fields: self
                .token_market_valuation_fields
                .ok_or_else(|| BuildError::missing_field("token_market_valuation_fields"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
            volume24h_usd: self
                .volume24h_usd
                .ok_or_else(|| BuildError::missing_field("volume24h_usd"))?,
            volume24h_usd_str: self
                .volume24h_usd_str
                .ok_or_else(|| BuildError::missing_field("volume24h_usd_str"))?,
        })
    }
}
