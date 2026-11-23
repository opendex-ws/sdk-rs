pub use crate::prelude::*;

/// Token associated with a developer address, including its chain, creation time, migration status, current market valuation, and all-time-high market data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DevTokenItem {
    #[serde(flatten)]
    pub token_migration_summary_fields: TokenMigrationSummary,
    #[serde(flatten)]
    pub token_market_valuation_fields: TokenMarketValuation,
    #[serde(flatten)]
    pub token_market_ath_fields: TokenMarketAth,
    /// Chain on which the token exists. One of SOL or RH.
    pub chain: DevTokenItemChain,
    /// Elapsed age of the token creation time, in whole seconds, measured when the response is serialized. It may differ between otherwise identical responses.
    #[serde(rename = "createdAtAgeSeconds")]
    pub created_at_age_seconds: i64,
    /// Token creation time as Unix epoch milliseconds.
    #[serde(rename = "createdAtTimestamp")]
    pub created_at_timestamp: i64,
    /// Token creation time as an ISO 8601 timestamp string, including its UTC offset.
    #[serde(rename = "createdAtTimestampStr")]
    pub created_at_timestamp_str: String,
    /// Address of the token.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
    /// Human-readable name of the token.
    #[serde(rename = "tokenName")]
    pub token_name: String,
    /// Short ticker symbol identifying the token.
    #[serde(rename = "tokenSymbol")]
    pub token_symbol: String,
}

impl DevTokenItem {
    pub fn builder() -> DevTokenItemBuilder {
        <DevTokenItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DevTokenItemBuilder {
    token_migration_summary_fields: Option<TokenMigrationSummary>,
    token_market_valuation_fields: Option<TokenMarketValuation>,
    token_market_ath_fields: Option<TokenMarketAth>,
    chain: Option<DevTokenItemChain>,
    created_at_age_seconds: Option<i64>,
    created_at_timestamp: Option<i64>,
    created_at_timestamp_str: Option<String>,
    token_address: Option<String>,
    token_name: Option<String>,
    token_symbol: Option<String>,
}

impl DevTokenItemBuilder {
    pub fn token_migration_summary_fields(mut self, value: TokenMigrationSummary) -> Self {
        self.token_migration_summary_fields = Some(value);
        self
    }

    pub fn token_market_valuation_fields(mut self, value: TokenMarketValuation) -> Self {
        self.token_market_valuation_fields = Some(value);
        self
    }

    pub fn token_market_ath_fields(mut self, value: TokenMarketAth) -> Self {
        self.token_market_ath_fields = Some(value);
        self
    }

    pub fn chain(mut self, value: DevTokenItemChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn created_at_age_seconds(mut self, value: i64) -> Self {
        self.created_at_age_seconds = Some(value);
        self
    }

    pub fn created_at_timestamp(mut self, value: i64) -> Self {
        self.created_at_timestamp = Some(value);
        self
    }

    pub fn created_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.created_at_timestamp_str = Some(value.into());
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    pub fn token_name(mut self, value: impl Into<String>) -> Self {
        self.token_name = Some(value.into());
        self
    }

    pub fn token_symbol(mut self, value: impl Into<String>) -> Self {
        self.token_symbol = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DevTokenItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_migration_summary_fields`](DevTokenItemBuilder::token_migration_summary_fields)
    /// - [`token_market_valuation_fields`](DevTokenItemBuilder::token_market_valuation_fields)
    /// - [`token_market_ath_fields`](DevTokenItemBuilder::token_market_ath_fields)
    /// - [`chain`](DevTokenItemBuilder::chain)
    /// - [`created_at_age_seconds`](DevTokenItemBuilder::created_at_age_seconds)
    /// - [`created_at_timestamp`](DevTokenItemBuilder::created_at_timestamp)
    /// - [`created_at_timestamp_str`](DevTokenItemBuilder::created_at_timestamp_str)
    /// - [`token_address`](DevTokenItemBuilder::token_address)
    /// - [`token_name`](DevTokenItemBuilder::token_name)
    /// - [`token_symbol`](DevTokenItemBuilder::token_symbol)
    pub fn build(self) -> Result<DevTokenItem, BuildError> {
        Ok(DevTokenItem {
            token_migration_summary_fields: self
                .token_migration_summary_fields
                .ok_or_else(|| BuildError::missing_field("token_migration_summary_fields"))?,
            token_market_valuation_fields: self
                .token_market_valuation_fields
                .ok_or_else(|| BuildError::missing_field("token_market_valuation_fields"))?,
            token_market_ath_fields: self
                .token_market_ath_fields
                .ok_or_else(|| BuildError::missing_field("token_market_ath_fields"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            created_at_age_seconds: self
                .created_at_age_seconds
                .ok_or_else(|| BuildError::missing_field("created_at_age_seconds"))?,
            created_at_timestamp: self
                .created_at_timestamp
                .ok_or_else(|| BuildError::missing_field("created_at_timestamp"))?,
            created_at_timestamp_str: self
                .created_at_timestamp_str
                .ok_or_else(|| BuildError::missing_field("created_at_timestamp_str"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_name: self
                .token_name
                .ok_or_else(|| BuildError::missing_field("token_name"))?,
            token_symbol: self
                .token_symbol
                .ok_or_else(|| BuildError::missing_field("token_symbol"))?,
        })
    }
}
