pub use crate::prelude::*;

/// Payload containing a token snapshot and the details of its migration to a new trading pair or platform.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenMigrationUpdate {
    /// Details of the token migration, including the chain, token, previous pair addresses, destination pair, and platform type.
    pub delta: TokenMigrationDelta,
    /// Snapshot of the token associated with the migration.
    pub token: TokenSnapshot,
}

impl TokenMigrationUpdate {
    pub fn builder() -> TokenMigrationUpdateBuilder {
        <TokenMigrationUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMigrationUpdateBuilder {
    delta: Option<TokenMigrationDelta>,
    token: Option<TokenSnapshot>,
}

impl TokenMigrationUpdateBuilder {
    pub fn delta(mut self, value: TokenMigrationDelta) -> Self {
        self.delta = Some(value);
        self
    }

    pub fn token(mut self, value: TokenSnapshot) -> Self {
        self.token = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMigrationUpdate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`delta`](TokenMigrationUpdateBuilder::delta)
    /// - [`token`](TokenMigrationUpdateBuilder::token)
    pub fn build(self) -> Result<TokenMigrationUpdate, BuildError> {
        Ok(TokenMigrationUpdate {
            delta: self
                .delta
                .ok_or_else(|| BuildError::missing_field("delta"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
        })
    }
}
