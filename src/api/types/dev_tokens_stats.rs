pub use crate::prelude::*;

/// Aggregate migration counts and details for the developer's token with the highest market capitalization.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DevTokensStats {
    /// Highest market-cap value among the developer's eligible tokens.
    #[serde(rename = "highestMarketCapNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub highest_market_cap_native: f64,
    /// Exact decimal string for `highestMarketCapNative`.
    #[serde(rename = "highestMarketCapNativeStr")]
    pub highest_market_cap_native_str: String,
    /// Address of the developer's highest market-cap token.
    #[serde(rename = "highestMarketCapTokenAddress")]
    pub highest_market_cap_token_address: String,
    /// Name of the developer's token with the highest market capitalization.
    #[serde(rename = "highestMarketCapTokenName")]
    pub highest_market_cap_token_name: String,
    /// Symbol of the developer's token with the highest market capitalization.
    #[serde(rename = "highestMarketCapTokenSymbol")]
    pub highest_market_cap_token_symbol: String,
    /// Highest market capitalization in USD across all the developer's tokens, not just this page.
    #[serde(rename = "highestMarketCapUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub highest_market_cap_usd: f64,
    /// Exact decimal string for `highestMarketCapUsd`.
    #[serde(rename = "highestMarketCapUsdStr")]
    pub highest_market_cap_usd_str: String,
    /// Number of the developer's tokens that have migrated off their bonding curve.
    pub migrated: i64,
    /// Number of the developer's tokens still on their bonding curve.
    #[serde(rename = "notMigrated")]
    pub not_migrated: i64,
    /// Total number of tokens by this developer.
    pub total: i64,
}

impl DevTokensStats {
    pub fn builder() -> DevTokensStatsBuilder {
        <DevTokensStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DevTokensStatsBuilder {
    highest_market_cap_native: Option<f64>,
    highest_market_cap_native_str: Option<String>,
    highest_market_cap_token_address: Option<String>,
    highest_market_cap_token_name: Option<String>,
    highest_market_cap_token_symbol: Option<String>,
    highest_market_cap_usd: Option<f64>,
    highest_market_cap_usd_str: Option<String>,
    migrated: Option<i64>,
    not_migrated: Option<i64>,
    total: Option<i64>,
}

impl DevTokensStatsBuilder {
    pub fn highest_market_cap_native(mut self, value: f64) -> Self {
        self.highest_market_cap_native = Some(value);
        self
    }

    pub fn highest_market_cap_native_str(mut self, value: impl Into<String>) -> Self {
        self.highest_market_cap_native_str = Some(value.into());
        self
    }

    pub fn highest_market_cap_token_address(mut self, value: impl Into<String>) -> Self {
        self.highest_market_cap_token_address = Some(value.into());
        self
    }

    pub fn highest_market_cap_token_name(mut self, value: impl Into<String>) -> Self {
        self.highest_market_cap_token_name = Some(value.into());
        self
    }

    pub fn highest_market_cap_token_symbol(mut self, value: impl Into<String>) -> Self {
        self.highest_market_cap_token_symbol = Some(value.into());
        self
    }

    pub fn highest_market_cap_usd(mut self, value: f64) -> Self {
        self.highest_market_cap_usd = Some(value);
        self
    }

    pub fn highest_market_cap_usd_str(mut self, value: impl Into<String>) -> Self {
        self.highest_market_cap_usd_str = Some(value.into());
        self
    }

    pub fn migrated(mut self, value: i64) -> Self {
        self.migrated = Some(value);
        self
    }

    pub fn not_migrated(mut self, value: i64) -> Self {
        self.not_migrated = Some(value);
        self
    }

    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DevTokensStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`highest_market_cap_native`](DevTokensStatsBuilder::highest_market_cap_native)
    /// - [`highest_market_cap_native_str`](DevTokensStatsBuilder::highest_market_cap_native_str)
    /// - [`highest_market_cap_token_address`](DevTokensStatsBuilder::highest_market_cap_token_address)
    /// - [`highest_market_cap_token_name`](DevTokensStatsBuilder::highest_market_cap_token_name)
    /// - [`highest_market_cap_token_symbol`](DevTokensStatsBuilder::highest_market_cap_token_symbol)
    /// - [`highest_market_cap_usd`](DevTokensStatsBuilder::highest_market_cap_usd)
    /// - [`highest_market_cap_usd_str`](DevTokensStatsBuilder::highest_market_cap_usd_str)
    /// - [`migrated`](DevTokensStatsBuilder::migrated)
    /// - [`not_migrated`](DevTokensStatsBuilder::not_migrated)
    /// - [`total`](DevTokensStatsBuilder::total)
    pub fn build(self) -> Result<DevTokensStats, BuildError> {
        Ok(DevTokensStats {
            highest_market_cap_native: self
                .highest_market_cap_native
                .ok_or_else(|| BuildError::missing_field("highest_market_cap_native"))?,
            highest_market_cap_native_str: self
                .highest_market_cap_native_str
                .ok_or_else(|| BuildError::missing_field("highest_market_cap_native_str"))?,
            highest_market_cap_token_address: self
                .highest_market_cap_token_address
                .ok_or_else(|| BuildError::missing_field("highest_market_cap_token_address"))?,
            highest_market_cap_token_name: self
                .highest_market_cap_token_name
                .ok_or_else(|| BuildError::missing_field("highest_market_cap_token_name"))?,
            highest_market_cap_token_symbol: self
                .highest_market_cap_token_symbol
                .ok_or_else(|| BuildError::missing_field("highest_market_cap_token_symbol"))?,
            highest_market_cap_usd: self
                .highest_market_cap_usd
                .ok_or_else(|| BuildError::missing_field("highest_market_cap_usd"))?,
            highest_market_cap_usd_str: self
                .highest_market_cap_usd_str
                .ok_or_else(|| BuildError::missing_field("highest_market_cap_usd_str"))?,
            migrated: self
                .migrated
                .ok_or_else(|| BuildError::missing_field("migrated"))?,
            not_migrated: self
                .not_migrated
                .ok_or_else(|| BuildError::missing_field("not_migrated"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
        })
    }
}
