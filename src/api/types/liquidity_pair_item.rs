pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct LiquidityPairItem {
    pub chain: SupportedChainName,
    #[serde(rename = "createdAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<i64>,
    #[serde(rename = "isBestPair")]
    #[serde(default)]
    pub is_best_pair: bool,
    #[serde(default)]
    pub liquidity: StringEncodedDecimal,
    #[serde(rename = "pairAddress")]
    #[serde(default)]
    pub pair_address: String,
    #[serde(rename = "priceUsd")]
    #[serde(default)]
    pub price_usd: StringEncodedDecimal,
    #[serde(rename = "routerAddress")]
    #[serde(default)]
    pub router_address: String,
    #[serde(rename = "routerName")]
    #[serde(default)]
    pub router_name: String,
    #[serde(rename = "token0Address")]
    #[serde(default)]
    pub token0address: String,
    #[serde(rename = "token0Symbol")]
    #[serde(default)]
    pub token0symbol: String,
    #[serde(rename = "token1Address")]
    #[serde(default)]
    pub token1address: String,
    #[serde(rename = "token1Symbol")]
    #[serde(default)]
    pub token1symbol: String,
    #[serde(default)]
    pub volume24h: StringEncodedDecimal,
}

impl LiquidityPairItem {
    pub fn builder() -> LiquidityPairItemBuilder {
        <LiquidityPairItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LiquidityPairItemBuilder {
    chain: Option<SupportedChainName>,
    created_at: Option<i64>,
    is_best_pair: Option<bool>,
    liquidity: Option<StringEncodedDecimal>,
    pair_address: Option<String>,
    price_usd: Option<StringEncodedDecimal>,
    router_address: Option<String>,
    router_name: Option<String>,
    token0address: Option<String>,
    token0symbol: Option<String>,
    token1address: Option<String>,
    token1symbol: Option<String>,
    volume24h: Option<StringEncodedDecimal>,
}

impl LiquidityPairItemBuilder {
    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn created_at(mut self, value: i64) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn is_best_pair(mut self, value: bool) -> Self {
        self.is_best_pair = Some(value);
        self
    }

    pub fn liquidity(mut self, value: StringEncodedDecimal) -> Self {
        self.liquidity = Some(value);
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn price_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.price_usd = Some(value);
        self
    }

    pub fn router_address(mut self, value: impl Into<String>) -> Self {
        self.router_address = Some(value.into());
        self
    }

    pub fn router_name(mut self, value: impl Into<String>) -> Self {
        self.router_name = Some(value.into());
        self
    }

    pub fn token0address(mut self, value: impl Into<String>) -> Self {
        self.token0address = Some(value.into());
        self
    }

    pub fn token0symbol(mut self, value: impl Into<String>) -> Self {
        self.token0symbol = Some(value.into());
        self
    }

    pub fn token1address(mut self, value: impl Into<String>) -> Self {
        self.token1address = Some(value.into());
        self
    }

    pub fn token1symbol(mut self, value: impl Into<String>) -> Self {
        self.token1symbol = Some(value.into());
        self
    }

    pub fn volume24h(mut self, value: StringEncodedDecimal) -> Self {
        self.volume24h = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LiquidityPairItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](LiquidityPairItemBuilder::chain)
    /// - [`is_best_pair`](LiquidityPairItemBuilder::is_best_pair)
    /// - [`liquidity`](LiquidityPairItemBuilder::liquidity)
    /// - [`pair_address`](LiquidityPairItemBuilder::pair_address)
    /// - [`price_usd`](LiquidityPairItemBuilder::price_usd)
    /// - [`router_address`](LiquidityPairItemBuilder::router_address)
    /// - [`router_name`](LiquidityPairItemBuilder::router_name)
    /// - [`token0address`](LiquidityPairItemBuilder::token0address)
    /// - [`token0symbol`](LiquidityPairItemBuilder::token0symbol)
    /// - [`token1address`](LiquidityPairItemBuilder::token1address)
    /// - [`token1symbol`](LiquidityPairItemBuilder::token1symbol)
    /// - [`volume24h`](LiquidityPairItemBuilder::volume24h)
    pub fn build(self) -> Result<LiquidityPairItem, BuildError> {
        Ok(LiquidityPairItem {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            created_at: self.created_at,
            is_best_pair: self
                .is_best_pair
                .ok_or_else(|| BuildError::missing_field("is_best_pair"))?,
            liquidity: self
                .liquidity
                .ok_or_else(|| BuildError::missing_field("liquidity"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            price_usd: self
                .price_usd
                .ok_or_else(|| BuildError::missing_field("price_usd"))?,
            router_address: self
                .router_address
                .ok_or_else(|| BuildError::missing_field("router_address"))?,
            router_name: self
                .router_name
                .ok_or_else(|| BuildError::missing_field("router_name"))?,
            token0address: self
                .token0address
                .ok_or_else(|| BuildError::missing_field("token0address"))?,
            token0symbol: self
                .token0symbol
                .ok_or_else(|| BuildError::missing_field("token0symbol"))?,
            token1address: self
                .token1address
                .ok_or_else(|| BuildError::missing_field("token1address"))?,
            token1symbol: self
                .token1symbol
                .ok_or_else(|| BuildError::missing_field("token1symbol"))?,
            volume24h: self
                .volume24h
                .ok_or_else(|| BuildError::missing_field("volume24h"))?,
        })
    }
}
