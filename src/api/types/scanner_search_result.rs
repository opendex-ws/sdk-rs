pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ScannerSearchResult {
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub age: DateTime<FixedOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buys: Option<i64>,
    #[serde(rename = "callCount")]
    #[serde(default)]
    pub call_count: i64,
    pub chain: SupportedChainName,
    #[serde(default)]
    pub liquidity: StringEncodedDecimal,
    #[serde(rename = "marketCap")]
    #[serde(default)]
    pub market_cap: StringEncodedDecimal,
    #[serde(rename = "pairAddress")]
    #[serde(default)]
    pub pair_address: String,
    #[serde(default)]
    pub price: StringEncodedDecimal,
    #[serde(rename = "priceChangePercent")]
    #[serde(default)]
    pub price_change_percent: StringEncodedDecimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sells: Option<i64>,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: String,
    #[serde(rename = "tokenImage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_image: Option<String>,
    #[serde(rename = "tokenName")]
    #[serde(default)]
    pub token_name: String,
    #[serde(rename = "tokenSymbol")]
    #[serde(default)]
    pub token_symbol: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<i64>,
    #[serde(default)]
    pub volume: StringEncodedDecimal,
}

impl ScannerSearchResult {
    pub fn builder() -> ScannerSearchResultBuilder {
        <ScannerSearchResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerSearchResultBuilder {
    age: Option<DateTime<FixedOffset>>,
    buys: Option<i64>,
    call_count: Option<i64>,
    chain: Option<SupportedChainName>,
    liquidity: Option<StringEncodedDecimal>,
    market_cap: Option<StringEncodedDecimal>,
    pair_address: Option<String>,
    price: Option<StringEncodedDecimal>,
    price_change_percent: Option<StringEncodedDecimal>,
    sells: Option<i64>,
    token_address: Option<String>,
    token_image: Option<String>,
    token_name: Option<String>,
    token_symbol: Option<String>,
    transactions: Option<i64>,
    volume: Option<StringEncodedDecimal>,
}

impl ScannerSearchResultBuilder {
    pub fn age(mut self, value: DateTime<FixedOffset>) -> Self {
        self.age = Some(value);
        self
    }

    pub fn buys(mut self, value: i64) -> Self {
        self.buys = Some(value);
        self
    }

    pub fn call_count(mut self, value: i64) -> Self {
        self.call_count = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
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

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn price(mut self, value: StringEncodedDecimal) -> Self {
        self.price = Some(value);
        self
    }

    pub fn price_change_percent(mut self, value: StringEncodedDecimal) -> Self {
        self.price_change_percent = Some(value);
        self
    }

    pub fn sells(mut self, value: i64) -> Self {
        self.sells = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    pub fn token_image(mut self, value: impl Into<String>) -> Self {
        self.token_image = Some(value.into());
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

    pub fn transactions(mut self, value: i64) -> Self {
        self.transactions = Some(value);
        self
    }

    pub fn volume(mut self, value: StringEncodedDecimal) -> Self {
        self.volume = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerSearchResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`age`](ScannerSearchResultBuilder::age)
    /// - [`call_count`](ScannerSearchResultBuilder::call_count)
    /// - [`chain`](ScannerSearchResultBuilder::chain)
    /// - [`liquidity`](ScannerSearchResultBuilder::liquidity)
    /// - [`market_cap`](ScannerSearchResultBuilder::market_cap)
    /// - [`pair_address`](ScannerSearchResultBuilder::pair_address)
    /// - [`price`](ScannerSearchResultBuilder::price)
    /// - [`price_change_percent`](ScannerSearchResultBuilder::price_change_percent)
    /// - [`token_address`](ScannerSearchResultBuilder::token_address)
    /// - [`token_name`](ScannerSearchResultBuilder::token_name)
    /// - [`token_symbol`](ScannerSearchResultBuilder::token_symbol)
    /// - [`volume`](ScannerSearchResultBuilder::volume)
    pub fn build(self) -> Result<ScannerSearchResult, BuildError> {
        Ok(ScannerSearchResult {
            age: self.age.ok_or_else(|| BuildError::missing_field("age"))?,
            buys: self.buys,
            call_count: self
                .call_count
                .ok_or_else(|| BuildError::missing_field("call_count"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            liquidity: self
                .liquidity
                .ok_or_else(|| BuildError::missing_field("liquidity"))?,
            market_cap: self
                .market_cap
                .ok_or_else(|| BuildError::missing_field("market_cap"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            price: self
                .price
                .ok_or_else(|| BuildError::missing_field("price"))?,
            price_change_percent: self
                .price_change_percent
                .ok_or_else(|| BuildError::missing_field("price_change_percent"))?,
            sells: self.sells,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_image: self.token_image,
            token_name: self
                .token_name
                .ok_or_else(|| BuildError::missing_field("token_name"))?,
            token_symbol: self
                .token_symbol
                .ok_or_else(|| BuildError::missing_field("token_symbol"))?,
            transactions: self.transactions,
            volume: self
                .volume
                .ok_or_else(|| BuildError::missing_field("volume"))?,
        })
    }
}
