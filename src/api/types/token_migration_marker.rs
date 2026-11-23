pub use crate::prelude::*;

/// The moment the token graduated from its bonding curve to its AMM pair.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenMigrationMarker {
    /// address. Format depends on chain: base58 for Solana, hex 0x-prefixed for EVM chains.
    #[serde(rename = "fromPair")]
    pub from_pair: String,
    /// Age in seconds at serialization time.
    #[serde(rename = "migratedAtAgeSeconds")]
    pub migrated_at_age_seconds: i64,
    /// Unix epoch milliseconds.
    #[serde(rename = "migratedAtTimestamp")]
    pub migrated_at_timestamp: i64,
    /// ISO 8601 timestamp string.
    #[serde(rename = "migratedAtTimestampStr")]
    pub migrated_at_timestamp_str: String,
    /// address. Format depends on chain: base58 for Solana, hex 0x-prefixed for EVM chains.
    #[serde(rename = "toPair")]
    pub to_pair: String,
}

impl TokenMigrationMarker {
    pub fn builder() -> TokenMigrationMarkerBuilder {
        <TokenMigrationMarkerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMigrationMarkerBuilder {
    from_pair: Option<String>,
    migrated_at_age_seconds: Option<i64>,
    migrated_at_timestamp: Option<i64>,
    migrated_at_timestamp_str: Option<String>,
    to_pair: Option<String>,
}

impl TokenMigrationMarkerBuilder {
    pub fn from_pair(mut self, value: impl Into<String>) -> Self {
        self.from_pair = Some(value.into());
        self
    }

    pub fn migrated_at_age_seconds(mut self, value: i64) -> Self {
        self.migrated_at_age_seconds = Some(value);
        self
    }

    pub fn migrated_at_timestamp(mut self, value: i64) -> Self {
        self.migrated_at_timestamp = Some(value);
        self
    }

    pub fn migrated_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.migrated_at_timestamp_str = Some(value.into());
        self
    }

    pub fn to_pair(mut self, value: impl Into<String>) -> Self {
        self.to_pair = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenMigrationMarker`].
    /// This method will fail if any of the following fields are not set:
    /// - [`from_pair`](TokenMigrationMarkerBuilder::from_pair)
    /// - [`migrated_at_age_seconds`](TokenMigrationMarkerBuilder::migrated_at_age_seconds)
    /// - [`migrated_at_timestamp`](TokenMigrationMarkerBuilder::migrated_at_timestamp)
    /// - [`migrated_at_timestamp_str`](TokenMigrationMarkerBuilder::migrated_at_timestamp_str)
    /// - [`to_pair`](TokenMigrationMarkerBuilder::to_pair)
    pub fn build(self) -> Result<TokenMigrationMarker, BuildError> {
        Ok(TokenMigrationMarker {
            from_pair: self
                .from_pair
                .ok_or_else(|| BuildError::missing_field("from_pair"))?,
            migrated_at_age_seconds: self
                .migrated_at_age_seconds
                .ok_or_else(|| BuildError::missing_field("migrated_at_age_seconds"))?,
            migrated_at_timestamp: self
                .migrated_at_timestamp
                .ok_or_else(|| BuildError::missing_field("migrated_at_timestamp"))?,
            migrated_at_timestamp_str: self
                .migrated_at_timestamp_str
                .ok_or_else(|| BuildError::missing_field("migrated_at_timestamp_str"))?,
            to_pair: self
                .to_pair
                .ok_or_else(|| BuildError::missing_field("to_pair"))?,
        })
    }
}
