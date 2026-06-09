pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistCall {
    #[serde(rename = "athMcap")]
    #[serde(default)]
    pub ath_mcap: StringEncodedDecimal,
    #[serde(rename = "athMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ath_multiplier: Option<StringEncodedDecimal>,
    #[serde(rename = "athTimestamp")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub ath_timestamp: DateTime<FixedOffset>,
    #[serde(rename = "athTokenPrice")]
    #[serde(default)]
    pub ath_token_price: StringEncodedDecimal,
    #[serde(rename = "callType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_type: Option<String>,
    #[serde(rename = "callerId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_id: Option<String>,
    pub chain: SupportedChainName,
    #[serde(rename = "channelName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_name: Option<String>,
    #[serde(rename = "currentMcap")]
    #[serde(default)]
    pub current_mcap: StringEncodedDecimal,
    #[serde(rename = "initialMarketCap")]
    #[serde(default)]
    pub initial_market_cap: StringEncodedDecimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiplier: Option<StringEncodedDecimal>,
    #[serde(rename = "pairAddress")]
    #[serde(default)]
    pub pair_address: String,
    #[serde(rename = "priceTimestamp")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub price_timestamp: DateTime<FixedOffset>,
    #[serde(default)]
    pub rugged: bool,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub timestamp: DateTime<FixedOffset>,
    pub token0: WatchlistTokenInfo,
    pub token1: WatchlistTokenInfo,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: String,
    #[serde(rename = "tokenPrice")]
    #[serde(default)]
    pub token_price: StringEncodedDecimal,
    #[serde(rename = "totalSupplyFormatted")]
    #[serde(default)]
    pub total_supply_formatted: StringEncodedDecimal,
}

impl WatchlistCall {
    pub fn builder() -> WatchlistCallBuilder {
        <WatchlistCallBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistCallBuilder {
    ath_mcap: Option<StringEncodedDecimal>,
    ath_multiplier: Option<StringEncodedDecimal>,
    ath_timestamp: Option<DateTime<FixedOffset>>,
    ath_token_price: Option<StringEncodedDecimal>,
    call_type: Option<String>,
    caller_id: Option<String>,
    chain: Option<SupportedChainName>,
    channel_name: Option<String>,
    current_mcap: Option<StringEncodedDecimal>,
    initial_market_cap: Option<StringEncodedDecimal>,
    multiplier: Option<StringEncodedDecimal>,
    pair_address: Option<String>,
    price_timestamp: Option<DateTime<FixedOffset>>,
    rugged: Option<bool>,
    timestamp: Option<DateTime<FixedOffset>>,
    token0: Option<WatchlistTokenInfo>,
    token1: Option<WatchlistTokenInfo>,
    token_address: Option<String>,
    token_price: Option<StringEncodedDecimal>,
    total_supply_formatted: Option<StringEncodedDecimal>,
}

impl WatchlistCallBuilder {
    pub fn ath_mcap(mut self, value: StringEncodedDecimal) -> Self {
        self.ath_mcap = Some(value);
        self
    }

    pub fn ath_multiplier(mut self, value: StringEncodedDecimal) -> Self {
        self.ath_multiplier = Some(value);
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

    pub fn call_type(mut self, value: impl Into<String>) -> Self {
        self.call_type = Some(value.into());
        self
    }

    pub fn caller_id(mut self, value: impl Into<String>) -> Self {
        self.caller_id = Some(value.into());
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn channel_name(mut self, value: impl Into<String>) -> Self {
        self.channel_name = Some(value.into());
        self
    }

    pub fn current_mcap(mut self, value: StringEncodedDecimal) -> Self {
        self.current_mcap = Some(value);
        self
    }

    pub fn initial_market_cap(mut self, value: StringEncodedDecimal) -> Self {
        self.initial_market_cap = Some(value);
        self
    }

    pub fn multiplier(mut self, value: StringEncodedDecimal) -> Self {
        self.multiplier = Some(value);
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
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

    pub fn token0(mut self, value: WatchlistTokenInfo) -> Self {
        self.token0 = Some(value);
        self
    }

    pub fn token1(mut self, value: WatchlistTokenInfo) -> Self {
        self.token1 = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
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

    /// Consumes the builder and constructs a [`WatchlistCall`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ath_mcap`](WatchlistCallBuilder::ath_mcap)
    /// - [`ath_timestamp`](WatchlistCallBuilder::ath_timestamp)
    /// - [`ath_token_price`](WatchlistCallBuilder::ath_token_price)
    /// - [`chain`](WatchlistCallBuilder::chain)
    /// - [`current_mcap`](WatchlistCallBuilder::current_mcap)
    /// - [`initial_market_cap`](WatchlistCallBuilder::initial_market_cap)
    /// - [`pair_address`](WatchlistCallBuilder::pair_address)
    /// - [`price_timestamp`](WatchlistCallBuilder::price_timestamp)
    /// - [`rugged`](WatchlistCallBuilder::rugged)
    /// - [`timestamp`](WatchlistCallBuilder::timestamp)
    /// - [`token0`](WatchlistCallBuilder::token0)
    /// - [`token1`](WatchlistCallBuilder::token1)
    /// - [`token_address`](WatchlistCallBuilder::token_address)
    /// - [`token_price`](WatchlistCallBuilder::token_price)
    /// - [`total_supply_formatted`](WatchlistCallBuilder::total_supply_formatted)
    pub fn build(self) -> Result<WatchlistCall, BuildError> {
        Ok(WatchlistCall {
            ath_mcap: self
                .ath_mcap
                .ok_or_else(|| BuildError::missing_field("ath_mcap"))?,
            ath_multiplier: self.ath_multiplier,
            ath_timestamp: self
                .ath_timestamp
                .ok_or_else(|| BuildError::missing_field("ath_timestamp"))?,
            ath_token_price: self
                .ath_token_price
                .ok_or_else(|| BuildError::missing_field("ath_token_price"))?,
            call_type: self.call_type,
            caller_id: self.caller_id,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            channel_name: self.channel_name,
            current_mcap: self
                .current_mcap
                .ok_or_else(|| BuildError::missing_field("current_mcap"))?,
            initial_market_cap: self
                .initial_market_cap
                .ok_or_else(|| BuildError::missing_field("initial_market_cap"))?,
            multiplier: self.multiplier,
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
        })
    }
}
