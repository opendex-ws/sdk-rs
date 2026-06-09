pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct DevTokenItem {
    #[serde(default)]
    pub address: Address,
    #[serde(default)]
    pub ath: StringEncodedDecimal,
    pub chain: SupportedChainName,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub marketcap: StringEncodedDecimal,
    #[serde(default)]
    pub migrated: bool,
    /// Bonding curve graduation progress (0–100). See `TokenInfoResponse.migrationProgress`.
    #[serde(rename = "migrationProgress")]
    #[serde(default)]
    pub migration_progress: StringEncodedDecimal,
    #[serde(rename = "priceUsd")]
    #[serde(default)]
    pub price_usd: StringEncodedDecimal,
    #[serde(default)]
    pub symbol: String,
    #[serde(rename = "tokenImage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_image: Option<String>,
}

impl DevTokenItem {
    pub fn builder() -> DevTokenItemBuilder {
        <DevTokenItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DevTokenItemBuilder {
    address: Option<Address>,
    ath: Option<StringEncodedDecimal>,
    chain: Option<SupportedChainName>,
    created_at: Option<i64>,
    marketcap: Option<StringEncodedDecimal>,
    migrated: Option<bool>,
    migration_progress: Option<StringEncodedDecimal>,
    price_usd: Option<StringEncodedDecimal>,
    symbol: Option<String>,
    token_image: Option<String>,
}

impl DevTokenItemBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn ath(mut self, value: StringEncodedDecimal) -> Self {
        self.ath = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn created_at(mut self, value: i64) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn marketcap(mut self, value: StringEncodedDecimal) -> Self {
        self.marketcap = Some(value);
        self
    }

    pub fn migrated(mut self, value: bool) -> Self {
        self.migrated = Some(value);
        self
    }

    pub fn migration_progress(mut self, value: StringEncodedDecimal) -> Self {
        self.migration_progress = Some(value);
        self
    }

    pub fn price_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.price_usd = Some(value);
        self
    }

    pub fn symbol(mut self, value: impl Into<String>) -> Self {
        self.symbol = Some(value.into());
        self
    }

    pub fn token_image(mut self, value: impl Into<String>) -> Self {
        self.token_image = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DevTokenItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](DevTokenItemBuilder::address)
    /// - [`ath`](DevTokenItemBuilder::ath)
    /// - [`chain`](DevTokenItemBuilder::chain)
    /// - [`created_at`](DevTokenItemBuilder::created_at)
    /// - [`marketcap`](DevTokenItemBuilder::marketcap)
    /// - [`migrated`](DevTokenItemBuilder::migrated)
    /// - [`migration_progress`](DevTokenItemBuilder::migration_progress)
    /// - [`price_usd`](DevTokenItemBuilder::price_usd)
    /// - [`symbol`](DevTokenItemBuilder::symbol)
    pub fn build(self) -> Result<DevTokenItem, BuildError> {
        Ok(DevTokenItem {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            ath: self.ath.ok_or_else(|| BuildError::missing_field("ath"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            marketcap: self
                .marketcap
                .ok_or_else(|| BuildError::missing_field("marketcap"))?,
            migrated: self
                .migrated
                .ok_or_else(|| BuildError::missing_field("migrated"))?,
            migration_progress: self
                .migration_progress
                .ok_or_else(|| BuildError::missing_field("migration_progress"))?,
            price_usd: self
                .price_usd
                .ok_or_else(|| BuildError::missing_field("price_usd"))?,
            symbol: self
                .symbol
                .ok_or_else(|| BuildError::missing_field("symbol"))?,
            token_image: self.token_image,
        })
    }
}
