pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StandaloneStatsResponse {
    #[serde(default)]
    pub ath: StringEncodedDecimal,
    #[serde(rename = "athMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ath_multiplier: Option<StringEncodedDecimal>,
    #[serde(rename = "autoSlippage")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub auto_slippage: f64,
    #[serde(rename = "isFavourited")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_favourited: Option<bool>,
    #[serde(default)]
    pub liquidity: StringEncodedDecimal,
    #[serde(rename = "marketCap")]
    #[serde(default)]
    pub market_cap: StringEncodedDecimal,
    #[serde(default)]
    pub price: StringEncodedDecimal,
    #[serde(default)]
    pub stats: StatsInfo,
}

impl StandaloneStatsResponse {
    pub fn builder() -> StandaloneStatsResponseBuilder {
        <StandaloneStatsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StandaloneStatsResponseBuilder {
    ath: Option<StringEncodedDecimal>,
    ath_multiplier: Option<StringEncodedDecimal>,
    auto_slippage: Option<f64>,
    is_favourited: Option<bool>,
    liquidity: Option<StringEncodedDecimal>,
    market_cap: Option<StringEncodedDecimal>,
    price: Option<StringEncodedDecimal>,
    stats: Option<StatsInfo>,
}

impl StandaloneStatsResponseBuilder {
    pub fn ath(mut self, value: StringEncodedDecimal) -> Self {
        self.ath = Some(value);
        self
    }

    pub fn ath_multiplier(mut self, value: StringEncodedDecimal) -> Self {
        self.ath_multiplier = Some(value);
        self
    }

    pub fn auto_slippage(mut self, value: f64) -> Self {
        self.auto_slippage = Some(value);
        self
    }

    pub fn is_favourited(mut self, value: bool) -> Self {
        self.is_favourited = Some(value);
        self
    }

    pub fn liquidity(mut self, value: StringEncodedDecimal) -> Self {
        self.liquidity = Some(value);
        self
    }

    pub fn market_cap(mut self, value: StringEncodedDecimal) -> Self {
        self.market_cap = Some(value);
        self
    }

    pub fn price(mut self, value: StringEncodedDecimal) -> Self {
        self.price = Some(value);
        self
    }

    pub fn stats(mut self, value: StatsInfo) -> Self {
        self.stats = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StandaloneStatsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ath`](StandaloneStatsResponseBuilder::ath)
    /// - [`auto_slippage`](StandaloneStatsResponseBuilder::auto_slippage)
    /// - [`liquidity`](StandaloneStatsResponseBuilder::liquidity)
    /// - [`market_cap`](StandaloneStatsResponseBuilder::market_cap)
    /// - [`price`](StandaloneStatsResponseBuilder::price)
    /// - [`stats`](StandaloneStatsResponseBuilder::stats)
    pub fn build(self) -> Result<StandaloneStatsResponse, BuildError> {
        Ok(StandaloneStatsResponse {
            ath: self.ath.ok_or_else(|| BuildError::missing_field("ath"))?,
            ath_multiplier: self.ath_multiplier,
            auto_slippage: self
                .auto_slippage
                .ok_or_else(|| BuildError::missing_field("auto_slippage"))?,
            is_favourited: self.is_favourited,
            liquidity: self
                .liquidity
                .ok_or_else(|| BuildError::missing_field("liquidity"))?,
            market_cap: self
                .market_cap
                .ok_or_else(|| BuildError::missing_field("market_cap"))?,
            price: self
                .price
                .ok_or_else(|| BuildError::missing_field("price"))?,
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
        })
    }
}
