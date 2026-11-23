pub use crate::prelude::*;

/// All-time-high market data for the requested token or pair over the selected window, including the all-time-high timestamp and window start. The optional `since` query parameter is a Unix epoch timestamp in seconds; when omitted, the window starts at the resolved token or pair creation time.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenAthResponse {
    #[serde(flatten)]
    pub token_market_ath_fields: TokenMarketAth,
    /// Unix epoch milliseconds for when the all-time-high value in the window occurred. If no distinct ATH exists, this equals `sinceTimestamp`.
    #[serde(rename = "athTimestamp")]
    pub ath_timestamp: i64,
    /// ISO 8601 representation of `athTimestamp`, identifying when the all-time-high value in the window occurred.
    #[serde(rename = "athTimestampStr")]
    pub ath_timestamp_str: String,
    /// Start of the window the all-time high is measured over. Set by the `since` query parameter, or the token's creation time when `since` is omitted.
    #[serde(rename = "sinceTimestamp")]
    pub since_timestamp: i64,
    /// ISO 8601 representation of `sinceTimestamp`, identifying the start of the ATH window.
    #[serde(rename = "sinceTimestampStr")]
    pub since_timestamp_str: String,
}

impl TokenAthResponse {
    pub fn builder() -> TokenAthResponseBuilder {
        <TokenAthResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenAthResponseBuilder {
    token_market_ath_fields: Option<TokenMarketAth>,
    ath_timestamp: Option<i64>,
    ath_timestamp_str: Option<String>,
    since_timestamp: Option<i64>,
    since_timestamp_str: Option<String>,
}

impl TokenAthResponseBuilder {
    pub fn token_market_ath_fields(mut self, value: TokenMarketAth) -> Self {
        self.token_market_ath_fields = Some(value);
        self
    }

    pub fn ath_timestamp(mut self, value: i64) -> Self {
        self.ath_timestamp = Some(value);
        self
    }

    pub fn ath_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.ath_timestamp_str = Some(value.into());
        self
    }

    pub fn since_timestamp(mut self, value: i64) -> Self {
        self.since_timestamp = Some(value);
        self
    }

    pub fn since_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.since_timestamp_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenAthResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_market_ath_fields`](TokenAthResponseBuilder::token_market_ath_fields)
    /// - [`ath_timestamp`](TokenAthResponseBuilder::ath_timestamp)
    /// - [`ath_timestamp_str`](TokenAthResponseBuilder::ath_timestamp_str)
    /// - [`since_timestamp`](TokenAthResponseBuilder::since_timestamp)
    /// - [`since_timestamp_str`](TokenAthResponseBuilder::since_timestamp_str)
    pub fn build(self) -> Result<TokenAthResponse, BuildError> {
        Ok(TokenAthResponse {
            token_market_ath_fields: self
                .token_market_ath_fields
                .ok_or_else(|| BuildError::missing_field("token_market_ath_fields"))?,
            ath_timestamp: self
                .ath_timestamp
                .ok_or_else(|| BuildError::missing_field("ath_timestamp"))?,
            ath_timestamp_str: self
                .ath_timestamp_str
                .ok_or_else(|| BuildError::missing_field("ath_timestamp_str"))?,
            since_timestamp: self
                .since_timestamp
                .ok_or_else(|| BuildError::missing_field("since_timestamp"))?,
            since_timestamp_str: self
                .since_timestamp_str
                .ok_or_else(|| BuildError::missing_field("since_timestamp_str"))?,
        })
    }
}
