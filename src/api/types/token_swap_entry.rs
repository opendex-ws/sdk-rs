pub use crate::prelude::*;

/// A completed token-swap event, including the traded token, supply, swap amount, token quantity, token price, market capitalization at the time of the swap, direction, and timestamp.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenSwapEntry {
    #[serde(flatten)]
    pub token_swap_value_fields: TokenSwapValue,
    /// Seconds elapsed since `timestamp` when the response was built.
    #[serde(rename = "ageSeconds")]
    pub age_seconds: i64,
    /// Whether the wallet bought or sold the token.
    pub side: TokenSwapEntrySide,
    /// When the swap happened.
    pub timestamp: i64,
    /// ISO 8601 string for `timestamp`.
    #[serde(rename = "timestampStr")]
    pub timestamp_str: String,
}

impl TokenSwapEntry {
    pub fn builder() -> TokenSwapEntryBuilder {
        <TokenSwapEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSwapEntryBuilder {
    token_swap_value_fields: Option<TokenSwapValue>,
    age_seconds: Option<i64>,
    side: Option<TokenSwapEntrySide>,
    timestamp: Option<i64>,
    timestamp_str: Option<String>,
}

impl TokenSwapEntryBuilder {
    pub fn token_swap_value_fields(mut self, value: TokenSwapValue) -> Self {
        self.token_swap_value_fields = Some(value);
        self
    }

    pub fn age_seconds(mut self, value: i64) -> Self {
        self.age_seconds = Some(value);
        self
    }

    pub fn side(mut self, value: TokenSwapEntrySide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.timestamp_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenSwapEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_swap_value_fields`](TokenSwapEntryBuilder::token_swap_value_fields)
    /// - [`age_seconds`](TokenSwapEntryBuilder::age_seconds)
    /// - [`side`](TokenSwapEntryBuilder::side)
    /// - [`timestamp`](TokenSwapEntryBuilder::timestamp)
    /// - [`timestamp_str`](TokenSwapEntryBuilder::timestamp_str)
    pub fn build(self) -> Result<TokenSwapEntry, BuildError> {
        Ok(TokenSwapEntry {
            token_swap_value_fields: self
                .token_swap_value_fields
                .ok_or_else(|| BuildError::missing_field("token_swap_value_fields"))?,
            age_seconds: self
                .age_seconds
                .ok_or_else(|| BuildError::missing_field("age_seconds"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            timestamp_str: self
                .timestamp_str
                .ok_or_else(|| BuildError::missing_field("timestamp_str"))?,
        })
    }
}
