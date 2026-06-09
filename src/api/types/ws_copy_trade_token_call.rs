pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsCopyTradeTokenCall {
    #[serde(default)]
    pub ath: StringEncodedDecimal,
    #[serde(rename = "athTimestamp")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub ath_timestamp: DateTime<FixedOffset>,
    #[serde(rename = "athTokenPrice")]
    #[serde(default)]
    pub ath_token_price: StringEncodedDecimal,
    #[serde(rename = "chainId")]
    pub chain_id: SupportedChainId,
    #[serde(rename = "initialMarketCap")]
    #[serde(default)]
    pub initial_market_cap: StringEncodedDecimal,
    #[serde(rename = "pairAddress")]
    #[serde(default)]
    pub pair_address: Address,
    #[serde(rename = "priceTimestamp")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub price_timestamp: DateTime<FixedOffset>,
    #[serde(default)]
    pub rugged: bool,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub timestamp: DateTime<FixedOffset>,
    pub token0: Token,
    pub token1: Token,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: Address,
    #[serde(rename = "tokenPrice")]
    #[serde(default)]
    pub token_price: StringEncodedDecimal,
    #[serde(rename = "totalSupplyFormatted")]
    #[serde(default)]
    pub total_supply_formatted: StringEncodedDecimal,
    #[serde(rename = "senderMeta")]
    pub sender_meta: WsCopyTradeTokenCallSenderMeta,
}

impl WsCopyTradeTokenCall {
    pub fn builder() -> WsCopyTradeTokenCallBuilder {
        <WsCopyTradeTokenCallBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsCopyTradeTokenCallBuilder {
    ath: Option<StringEncodedDecimal>,
    ath_timestamp: Option<DateTime<FixedOffset>>,
    ath_token_price: Option<StringEncodedDecimal>,
    chain_id: Option<SupportedChainId>,
    initial_market_cap: Option<StringEncodedDecimal>,
    pair_address: Option<Address>,
    price_timestamp: Option<DateTime<FixedOffset>>,
    rugged: Option<bool>,
    timestamp: Option<DateTime<FixedOffset>>,
    token0: Option<Token>,
    token1: Option<Token>,
    token_address: Option<Address>,
    token_price: Option<StringEncodedDecimal>,
    total_supply_formatted: Option<StringEncodedDecimal>,
    sender_meta: Option<WsCopyTradeTokenCallSenderMeta>,
}

impl WsCopyTradeTokenCallBuilder {
    pub fn ath(mut self, value: StringEncodedDecimal) -> Self {
        self.ath = Some(value);
        self
    }

    pub fn ath_timestamp(mut self, value: DateTime<FixedOffset>) -> Self {
        self.ath_timestamp = Some(value);
        self
    }

    pub fn ath_token_price(mut self, value: StringEncodedDecimal) -> Self {
        self.ath_token_price = Some(value);
        self
    }

    pub fn chain_id(mut self, value: SupportedChainId) -> Self {
        self.chain_id = Some(value);
        self
    }

    pub fn initial_market_cap(mut self, value: StringEncodedDecimal) -> Self {
        self.initial_market_cap = Some(value);
        self
    }

    pub fn pair_address(mut self, value: Address) -> Self {
        self.pair_address = Some(value);
        self
    }

    pub fn price_timestamp(mut self, value: DateTime<FixedOffset>) -> Self {
        self.price_timestamp = Some(value);
        self
    }

    pub fn rugged(mut self, value: bool) -> Self {
        self.rugged = Some(value);
        self
    }

    pub fn timestamp(mut self, value: DateTime<FixedOffset>) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn token0(mut self, value: Token) -> Self {
        self.token0 = Some(value);
        self
    }

    pub fn token1(mut self, value: Token) -> Self {
        self.token1 = Some(value);
        self
    }

    pub fn token_address(mut self, value: Address) -> Self {
        self.token_address = Some(value);
        self
    }

    pub fn token_price(mut self, value: StringEncodedDecimal) -> Self {
        self.token_price = Some(value);
        self
    }

    pub fn total_supply_formatted(mut self, value: StringEncodedDecimal) -> Self {
        self.total_supply_formatted = Some(value);
        self
    }

    pub fn sender_meta(mut self, value: WsCopyTradeTokenCallSenderMeta) -> Self {
        self.sender_meta = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsCopyTradeTokenCall`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ath`](WsCopyTradeTokenCallBuilder::ath)
    /// - [`ath_timestamp`](WsCopyTradeTokenCallBuilder::ath_timestamp)
    /// - [`ath_token_price`](WsCopyTradeTokenCallBuilder::ath_token_price)
    /// - [`chain_id`](WsCopyTradeTokenCallBuilder::chain_id)
    /// - [`initial_market_cap`](WsCopyTradeTokenCallBuilder::initial_market_cap)
    /// - [`pair_address`](WsCopyTradeTokenCallBuilder::pair_address)
    /// - [`price_timestamp`](WsCopyTradeTokenCallBuilder::price_timestamp)
    /// - [`rugged`](WsCopyTradeTokenCallBuilder::rugged)
    /// - [`timestamp`](WsCopyTradeTokenCallBuilder::timestamp)
    /// - [`token0`](WsCopyTradeTokenCallBuilder::token0)
    /// - [`token1`](WsCopyTradeTokenCallBuilder::token1)
    /// - [`token_address`](WsCopyTradeTokenCallBuilder::token_address)
    /// - [`token_price`](WsCopyTradeTokenCallBuilder::token_price)
    /// - [`total_supply_formatted`](WsCopyTradeTokenCallBuilder::total_supply_formatted)
    /// - [`sender_meta`](WsCopyTradeTokenCallBuilder::sender_meta)
    pub fn build(self) -> Result<WsCopyTradeTokenCall, BuildError> {
        Ok(WsCopyTradeTokenCall {
            ath: self.ath.ok_or_else(|| BuildError::missing_field("ath"))?,
            ath_timestamp: self
                .ath_timestamp
                .ok_or_else(|| BuildError::missing_field("ath_timestamp"))?,
            ath_token_price: self
                .ath_token_price
                .ok_or_else(|| BuildError::missing_field("ath_token_price"))?,
            chain_id: self
                .chain_id
                .ok_or_else(|| BuildError::missing_field("chain_id"))?,
            initial_market_cap: self
                .initial_market_cap
                .ok_or_else(|| BuildError::missing_field("initial_market_cap"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            price_timestamp: self
                .price_timestamp
                .ok_or_else(|| BuildError::missing_field("price_timestamp"))?,
            rugged: self
                .rugged
                .ok_or_else(|| BuildError::missing_field("rugged"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            token0: self
                .token0
                .ok_or_else(|| BuildError::missing_field("token0"))?,
            token1: self
                .token1
                .ok_or_else(|| BuildError::missing_field("token1"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_price: self
                .token_price
                .ok_or_else(|| BuildError::missing_field("token_price"))?,
            total_supply_formatted: self
                .total_supply_formatted
                .ok_or_else(|| BuildError::missing_field("total_supply_formatted"))?,
            sender_meta: self
                .sender_meta
                .ok_or_else(|| BuildError::missing_field("sender_meta"))?,
        })
    }
}
