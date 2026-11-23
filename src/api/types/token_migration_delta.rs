pub use crate::prelude::*;

/// Identifies a token’s migration from its previous trading pair to a destination pair and platform.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TokenMigrationDelta {
    /// Chain on which the migration is recorded: SOL (Solana) or RH (Robinhood).
    pub chain: TokenMigrationDeltaChain,
    /// Address of the pair the token migrated to.
    #[serde(rename = "migratedToPairAddress")]
    pub migrated_to_pair_address: String,
    /// Optional address of the platform associated with the destination trading pair.
    #[serde(rename = "migratedToPlatformAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migrated_to_platform_address: Option<String>,
    /// Human-readable name of the destination platform corresponding to `migratedToPlatformType`. If omitted, use `migratedToPlatformType` to identify the platform.
    #[serde(rename = "migratedToPlatformName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migrated_to_platform_name: Option<String>,
    /// Type of the destination trading venue for the token migration.
    #[serde(rename = "migratedToPlatformType")]
    pub migrated_to_platform_type: TokenMigrationDeltaMigratedToPlatformType,
    /// Address of the trading pair from which the token migrated.
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    /// Address of the token that migrated.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
}

impl TokenMigrationDelta {
    pub fn builder() -> TokenMigrationDeltaBuilder {
        <TokenMigrationDeltaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMigrationDeltaBuilder {
    chain: Option<TokenMigrationDeltaChain>,
    migrated_to_pair_address: Option<String>,
    migrated_to_platform_address: Option<String>,
    migrated_to_platform_name: Option<String>,
    migrated_to_platform_type: Option<TokenMigrationDeltaMigratedToPlatformType>,
    pair_address: Option<String>,
    token_address: Option<String>,
}

impl TokenMigrationDeltaBuilder {
    pub fn chain(mut self, value: TokenMigrationDeltaChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn migrated_to_pair_address(mut self, value: impl Into<String>) -> Self {
        self.migrated_to_pair_address = Some(value.into());
        self
    }

    pub fn migrated_to_platform_address(mut self, value: impl Into<String>) -> Self {
        self.migrated_to_platform_address = Some(value.into());
        self
    }

    pub fn migrated_to_platform_name(mut self, value: impl Into<String>) -> Self {
        self.migrated_to_platform_name = Some(value.into());
        self
    }

    pub fn migrated_to_platform_type(
        mut self,
        value: TokenMigrationDeltaMigratedToPlatformType,
    ) -> Self {
        self.migrated_to_platform_type = Some(value);
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenMigrationDelta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](TokenMigrationDeltaBuilder::chain)
    /// - [`migrated_to_pair_address`](TokenMigrationDeltaBuilder::migrated_to_pair_address)
    /// - [`migrated_to_platform_type`](TokenMigrationDeltaBuilder::migrated_to_platform_type)
    /// - [`pair_address`](TokenMigrationDeltaBuilder::pair_address)
    /// - [`token_address`](TokenMigrationDeltaBuilder::token_address)
    pub fn build(self) -> Result<TokenMigrationDelta, BuildError> {
        Ok(TokenMigrationDelta {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            migrated_to_pair_address: self
                .migrated_to_pair_address
                .ok_or_else(|| BuildError::missing_field("migrated_to_pair_address"))?,
            migrated_to_platform_address: self.migrated_to_platform_address,
            migrated_to_platform_name: self.migrated_to_platform_name,
            migrated_to_platform_type: self
                .migrated_to_platform_type
                .ok_or_else(|| BuildError::missing_field("migrated_to_platform_type"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
        })
    }
}
