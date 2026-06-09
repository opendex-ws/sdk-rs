pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsMemecoinMigration {
    pub chain: SupportedChainName,
    #[serde(rename = "migratedToPairAddress")]
    #[serde(default)]
    pub migrated_to_pair_address: String,
    #[serde(rename = "migratedToRouterType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migrated_to_router_type: Option<String>,
    #[serde(rename = "pairAddress")]
    #[serde(default)]
    pub pair_address: String,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: String,
}

impl WsMemecoinMigration {
    pub fn builder() -> WsMemecoinMigrationBuilder {
        <WsMemecoinMigrationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsMemecoinMigrationBuilder {
    chain: Option<SupportedChainName>,
    migrated_to_pair_address: Option<String>,
    migrated_to_router_type: Option<String>,
    pair_address: Option<String>,
    token_address: Option<String>,
}

impl WsMemecoinMigrationBuilder {
    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn migrated_to_pair_address(mut self, value: impl Into<String>) -> Self {
        self.migrated_to_pair_address = Some(value.into());
        self
    }

    pub fn migrated_to_router_type(mut self, value: impl Into<String>) -> Self {
        self.migrated_to_router_type = Some(value.into());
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

    /// Consumes the builder and constructs a [`WsMemecoinMigration`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](WsMemecoinMigrationBuilder::chain)
    /// - [`migrated_to_pair_address`](WsMemecoinMigrationBuilder::migrated_to_pair_address)
    /// - [`pair_address`](WsMemecoinMigrationBuilder::pair_address)
    /// - [`token_address`](WsMemecoinMigrationBuilder::token_address)
    pub fn build(self) -> Result<WsMemecoinMigration, BuildError> {
        Ok(WsMemecoinMigration {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            migrated_to_pair_address: self
                .migrated_to_pair_address
                .ok_or_else(|| BuildError::missing_field("migrated_to_pair_address"))?,
            migrated_to_router_type: self.migrated_to_router_type,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
        })
    }
}
