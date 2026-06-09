pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WsTokenPriceSummary {
    #[serde(rename = "ageSeconds")]
    #[serde(default)]
    pub age_seconds: i64,
    #[serde(default)]
    pub liquidity: String,
    #[serde(rename = "marketCap")]
    #[serde(default)]
    pub market_cap: String,
    #[serde(default)]
    pub price: WsPrice,
    #[serde(default)]
    pub volume24h: String,
}

impl WsTokenPriceSummary {
    pub fn builder() -> WsTokenPriceSummaryBuilder {
        <WsTokenPriceSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenPriceSummaryBuilder {
    age_seconds: Option<i64>,
    liquidity: Option<String>,
    market_cap: Option<String>,
    price: Option<WsPrice>,
    volume24h: Option<String>,
}

impl WsTokenPriceSummaryBuilder {
    pub fn age_seconds(mut self, value: i64) -> Self {
        self.age_seconds = Some(value);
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

    pub fn price(mut self, value: WsPrice) -> Self {
        self.price = Some(value);
        self
    }

    pub fn volume24h(mut self, value: impl Into<String>) -> Self {
        self.volume24h = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsTokenPriceSummary`].
    /// This method will fail if any of the following fields are not set:
    /// - [`age_seconds`](WsTokenPriceSummaryBuilder::age_seconds)
    /// - [`liquidity`](WsTokenPriceSummaryBuilder::liquidity)
    /// - [`market_cap`](WsTokenPriceSummaryBuilder::market_cap)
    /// - [`price`](WsTokenPriceSummaryBuilder::price)
    /// - [`volume24h`](WsTokenPriceSummaryBuilder::volume24h)
    pub fn build(self) -> Result<WsTokenPriceSummary, BuildError> {
        Ok(WsTokenPriceSummary {
            age_seconds: self
                .age_seconds
                .ok_or_else(|| BuildError::missing_field("age_seconds"))?,
            liquidity: self
                .liquidity
                .ok_or_else(|| BuildError::missing_field("liquidity"))?,
            market_cap: self
                .market_cap
                .ok_or_else(|| BuildError::missing_field("market_cap"))?,
            price: self
                .price
                .ok_or_else(|| BuildError::missing_field("price"))?,
            volume24h: self
                .volume24h
                .ok_or_else(|| BuildError::missing_field("volume24h"))?,
        })
    }
}
