pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenStats {
    #[serde(rename = "autoSlippage")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub auto_slippage: f64,
    #[serde(default)]
    pub liquidity: String,
    #[serde(rename = "marketCap")]
    #[serde(default)]
    pub market_cap: String,
    #[serde(rename = "migrationProgress")]
    #[serde(default)]
    pub migration_progress: String,
    #[serde(default)]
    pub price: String,
    #[serde(default)]
    pub stats: WsTokenStatsInfo,
}

impl WsTokenStats {
    pub fn builder() -> WsTokenStatsBuilder {
        <WsTokenStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenStatsBuilder {
    auto_slippage: Option<f64>,
    liquidity: Option<String>,
    market_cap: Option<String>,
    migration_progress: Option<String>,
    price: Option<String>,
    stats: Option<WsTokenStatsInfo>,
}

impl WsTokenStatsBuilder {
    pub fn auto_slippage(mut self, value: f64) -> Self {
        self.auto_slippage = Some(value);
        self
    }

    pub fn liquidity(mut self, value: impl Into<String>) -> Self {
        self.liquidity = Some(value.into());
        self
    }

    pub fn market_cap(mut self, value: impl Into<String>) -> Self {
        self.market_cap = Some(value.into());
        self
    }

    pub fn migration_progress(mut self, value: impl Into<String>) -> Self {
        self.migration_progress = Some(value.into());
        self
    }

    pub fn price(mut self, value: impl Into<String>) -> Self {
        self.price = Some(value.into());
        self
    }

    pub fn stats(mut self, value: WsTokenStatsInfo) -> Self {
        self.stats = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsTokenStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`auto_slippage`](WsTokenStatsBuilder::auto_slippage)
    /// - [`liquidity`](WsTokenStatsBuilder::liquidity)
    /// - [`market_cap`](WsTokenStatsBuilder::market_cap)
    /// - [`migration_progress`](WsTokenStatsBuilder::migration_progress)
    /// - [`price`](WsTokenStatsBuilder::price)
    /// - [`stats`](WsTokenStatsBuilder::stats)
    pub fn build(self) -> Result<WsTokenStats, BuildError> {
        Ok(WsTokenStats {
            auto_slippage: self
                .auto_slippage
                .ok_or_else(|| BuildError::missing_field("auto_slippage"))?,
            liquidity: self
                .liquidity
                .ok_or_else(|| BuildError::missing_field("liquidity"))?,
            market_cap: self
                .market_cap
                .ok_or_else(|| BuildError::missing_field("market_cap"))?,
            migration_progress: self
                .migration_progress
                .ok_or_else(|| BuildError::missing_field("migration_progress"))?,
            price: self
                .price
                .ok_or_else(|| BuildError::missing_field("price"))?,
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
        })
    }
}
