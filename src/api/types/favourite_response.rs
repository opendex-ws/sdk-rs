pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct FavouriteResponse {
    pub chain: SupportedChainName,
    #[serde(rename = "imageUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    #[serde(rename = "marketCap")]
    #[serde(default)]
    pub market_cap: StringEncodedDecimal,
    #[serde(rename = "priceUsd")]
    #[serde(default)]
    pub price_usd: StringEncodedDecimal,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: String,
    #[serde(rename = "tokenDecimals")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_decimals: Option<i64>,
    #[serde(rename = "tokenName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_name: Option<String>,
    #[serde(rename = "tokenSymbol")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_symbol: Option<String>,
}

impl FavouriteResponse {
    pub fn builder() -> FavouriteResponseBuilder {
        <FavouriteResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FavouriteResponseBuilder {
    chain: Option<SupportedChainName>,
    image_url: Option<String>,
    market_cap: Option<StringEncodedDecimal>,
    price_usd: Option<StringEncodedDecimal>,
    token_address: Option<String>,
    token_decimals: Option<i64>,
    token_name: Option<String>,
    token_symbol: Option<String>,
}

impl FavouriteResponseBuilder {
    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn image_url(mut self, value: impl Into<String>) -> Self {
        self.image_url = Some(value.into());
        self
    }

    pub fn market_cap(mut self, value: StringEncodedDecimal) -> Self {
        self.market_cap = Some(value);
        self
    }

    pub fn price_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.price_usd = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    pub fn token_decimals(mut self, value: i64) -> Self {
        self.token_decimals = Some(value);
        self
    }

    pub fn token_name(mut self, value: impl Into<String>) -> Self {
        self.token_name = Some(value.into());
        self
    }

    pub fn token_symbol(mut self, value: impl Into<String>) -> Self {
        self.token_symbol = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`FavouriteResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](FavouriteResponseBuilder::chain)
    /// - [`market_cap`](FavouriteResponseBuilder::market_cap)
    /// - [`price_usd`](FavouriteResponseBuilder::price_usd)
    /// - [`token_address`](FavouriteResponseBuilder::token_address)
    pub fn build(self) -> Result<FavouriteResponse, BuildError> {
        Ok(FavouriteResponse {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            image_url: self.image_url,
            market_cap: self
                .market_cap
                .ok_or_else(|| BuildError::missing_field("market_cap"))?,
            price_usd: self
                .price_usd
                .ok_or_else(|| BuildError::missing_field("price_usd"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_decimals: self.token_decimals,
            token_name: self.token_name,
            token_symbol: self.token_symbol,
        })
    }
}
