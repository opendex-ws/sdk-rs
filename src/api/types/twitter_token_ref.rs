pub use crate::prelude::*;

/// Token context for an event, returned only when the mentioned token is associated with a supported chain.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TwitterTokenRef {
    /// Token address on the specified chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Chain containing the token: `SOL` and `RH`.
    pub chain: TwitterTokenRefChain,
    /// Image for the token, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Token market capitalization in USD. Null when unavailable or invalid.
    #[serde(rename = "marketCapUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub market_cap_usd: Option<f64>,
    /// Exact decimal string for `marketCapUsd`.
    #[serde(rename = "marketCapUsdStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_cap_usd_str: Option<String>,
    /// Token price in USD. Null when unavailable or invalid.
    #[serde(rename = "priceUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price_usd: Option<f64>,
    /// Token’s one-hour reference price in USD. Null when unavailable or invalid.
    #[serde(rename = "priceUsd1h")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price_usd1h: Option<f64>,
    /// Exact decimal string for `priceUsd1h`.
    #[serde(rename = "priceUsd1hStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_usd1h_str: Option<String>,
    /// Exact decimal string for `priceUsd`.
    #[serde(rename = "priceUsdStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_usd_str: Option<String>,
    /// Ticker symbol of the token, or `null` when unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
}

impl TwitterTokenRef {
    pub fn builder() -> TwitterTokenRefBuilder {
        <TwitterTokenRefBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterTokenRefBuilder {
    address: Option<String>,
    chain: Option<TwitterTokenRefChain>,
    image: Option<String>,
    market_cap_usd: Option<f64>,
    market_cap_usd_str: Option<String>,
    price_usd: Option<f64>,
    price_usd1h: Option<f64>,
    price_usd1h_str: Option<String>,
    price_usd_str: Option<String>,
    symbol: Option<String>,
}

impl TwitterTokenRefBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn chain(mut self, value: TwitterTokenRefChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn image(mut self, value: impl Into<String>) -> Self {
        self.image = Some(value.into());
        self
    }

    pub fn market_cap_usd(mut self, value: f64) -> Self {
        self.market_cap_usd = Some(value);
        self
    }

    pub fn market_cap_usd_str(mut self, value: impl Into<String>) -> Self {
        self.market_cap_usd_str = Some(value.into());
        self
    }

    pub fn price_usd(mut self, value: f64) -> Self {
        self.price_usd = Some(value);
        self
    }

    pub fn price_usd1h(mut self, value: f64) -> Self {
        self.price_usd1h = Some(value);
        self
    }

    pub fn price_usd1h_str(mut self, value: impl Into<String>) -> Self {
        self.price_usd1h_str = Some(value.into());
        self
    }

    pub fn price_usd_str(mut self, value: impl Into<String>) -> Self {
        self.price_usd_str = Some(value.into());
        self
    }

    pub fn symbol(mut self, value: impl Into<String>) -> Self {
        self.symbol = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TwitterTokenRef`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](TwitterTokenRefBuilder::chain)
    pub fn build(self) -> Result<TwitterTokenRef, BuildError> {
        Ok(TwitterTokenRef {
            address: self.address,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            image: self.image,
            market_cap_usd: self.market_cap_usd,
            market_cap_usd_str: self.market_cap_usd_str,
            price_usd: self.price_usd,
            price_usd1h: self.price_usd1h,
            price_usd1h_str: self.price_usd1h_str,
            price_usd_str: self.price_usd_str,
            symbol: self.symbol,
        })
    }
}
