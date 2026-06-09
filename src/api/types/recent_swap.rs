pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RecentSwap {
    pub chain: SupportedChainName,
    pub side: SwapType,
    #[serde(default)]
    pub timestamp: i64,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: Address,
    #[serde(rename = "tokenAmount")]
    #[serde(default)]
    pub token_amount: StringEncodedDecimal,
    #[serde(rename = "tokenPriceUsd")]
    #[serde(default)]
    pub token_price_usd: StringEncodedDecimal,
    #[serde(rename = "tokenSymbol")]
    #[serde(default)]
    pub token_symbol: String,
}

impl RecentSwap {
    pub fn builder() -> RecentSwapBuilder {
        <RecentSwapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecentSwapBuilder {
    chain: Option<SupportedChainName>,
    side: Option<SwapType>,
    timestamp: Option<i64>,
    token_address: Option<Address>,
    token_amount: Option<StringEncodedDecimal>,
    token_price_usd: Option<StringEncodedDecimal>,
    token_symbol: Option<String>,
}

impl RecentSwapBuilder {
    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn side(mut self, value: SwapType) -> Self {
        self.side = Some(value);
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn token_address(mut self, value: Address) -> Self {
        self.token_address = Some(value);
        self
    }

    pub fn token_amount(mut self, value: StringEncodedDecimal) -> Self {
        self.token_amount = Some(value);
        self
    }

    pub fn token_price_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.token_price_usd = Some(value);
        self
    }

    pub fn token_symbol(mut self, value: impl Into<String>) -> Self {
        self.token_symbol = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RecentSwap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](RecentSwapBuilder::chain)
    /// - [`side`](RecentSwapBuilder::side)
    /// - [`timestamp`](RecentSwapBuilder::timestamp)
    /// - [`token_address`](RecentSwapBuilder::token_address)
    /// - [`token_amount`](RecentSwapBuilder::token_amount)
    /// - [`token_price_usd`](RecentSwapBuilder::token_price_usd)
    /// - [`token_symbol`](RecentSwapBuilder::token_symbol)
    pub fn build(self) -> Result<RecentSwap, BuildError> {
        Ok(RecentSwap {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_amount: self
                .token_amount
                .ok_or_else(|| BuildError::missing_field("token_amount"))?,
            token_price_usd: self
                .token_price_usd
                .ok_or_else(|| BuildError::missing_field("token_price_usd"))?,
            token_symbol: self
                .token_symbol
                .ok_or_else(|| BuildError::missing_field("token_symbol"))?,
        })
    }
}
