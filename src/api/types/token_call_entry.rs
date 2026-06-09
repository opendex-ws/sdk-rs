pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenCallEntry {
    #[serde(rename = "athMarketCap")]
    #[serde(default)]
    pub ath_market_cap: StringEncodedDecimal,
    #[serde(rename = "athPrice")]
    #[serde(default)]
    pub ath_price: StringEncodedDecimal,
    #[serde(rename = "athTimestamp")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub ath_timestamp: DateTime<FixedOffset>,
    #[serde(rename = "callType")]
    pub call_type: V2TokenCallType,
    #[serde(rename = "callerId")]
    #[serde(default)]
    pub caller_id: String,
    #[serde(rename = "callerName")]
    #[serde(default)]
    pub caller_name: String,
    pub chain: SupportedChainName,
    #[serde(rename = "currentPrice")]
    #[serde(default)]
    pub current_price: StringEncodedDecimal,
    #[serde(rename = "initialMarketCap")]
    #[serde(default)]
    pub initial_market_cap: StringEncodedDecimal,
    #[serde(default)]
    pub losses: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiplier: Option<StringEncodedDecimal>,
    #[serde(rename = "pairAddress")]
    #[serde(default)]
    pub pair_address: Address,
    #[serde(default)]
    pub rugged: bool,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub timestamp: DateTime<FixedOffset>,
    #[serde(default)]
    pub token0: TokenCallToken,
    #[serde(default)]
    pub token1: TokenCallToken,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: Address,
    #[serde(rename = "winRate")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub win_rate: f64,
    #[serde(default)]
    pub wins: i64,
}

impl TokenCallEntry {
    pub fn builder() -> TokenCallEntryBuilder {
        <TokenCallEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenCallEntryBuilder {
    ath_market_cap: Option<StringEncodedDecimal>,
    ath_price: Option<StringEncodedDecimal>,
    ath_timestamp: Option<DateTime<FixedOffset>>,
    call_type: Option<V2TokenCallType>,
    caller_id: Option<String>,
    caller_name: Option<String>,
    chain: Option<SupportedChainName>,
    current_price: Option<StringEncodedDecimal>,
    initial_market_cap: Option<StringEncodedDecimal>,
    losses: Option<i64>,
    multiplier: Option<StringEncodedDecimal>,
    pair_address: Option<Address>,
    rugged: Option<bool>,
    timestamp: Option<DateTime<FixedOffset>>,
    token0: Option<TokenCallToken>,
    token1: Option<TokenCallToken>,
    token_address: Option<Address>,
    win_rate: Option<f64>,
    wins: Option<i64>,
}

impl TokenCallEntryBuilder {
    pub fn ath_market_cap(mut self, value: StringEncodedDecimal) -> Self {
        self.ath_market_cap = Some(value);
        self
    }

    pub fn ath_price(mut self, value: StringEncodedDecimal) -> Self {
        self.ath_price = Some(value);
        self
    }

    pub fn ath_timestamp(mut self, value: DateTime<FixedOffset>) -> Self {
        self.ath_timestamp = Some(value);
        self
    }

    pub fn call_type(mut self, value: V2TokenCallType) -> Self {
        self.call_type = Some(value);
        self
    }

    pub fn caller_id(mut self, value: impl Into<String>) -> Self {
        self.caller_id = Some(value.into());
        self
    }

    pub fn caller_name(mut self, value: impl Into<String>) -> Self {
        self.caller_name = Some(value.into());
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn current_price(mut self, value: StringEncodedDecimal) -> Self {
        self.current_price = Some(value);
        self
    }

    pub fn initial_market_cap(mut self, value: StringEncodedDecimal) -> Self {
        self.initial_market_cap = Some(value);
        self
    }

    pub fn losses(mut self, value: i64) -> Self {
        self.losses = Some(value);
        self
    }

    pub fn multiplier(mut self, value: StringEncodedDecimal) -> Self {
        self.multiplier = Some(value);
        self
    }

    pub fn pair_address(mut self, value: Address) -> Self {
        self.pair_address = Some(value);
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

    pub fn token0(mut self, value: TokenCallToken) -> Self {
        self.token0 = Some(value);
        self
    }

    pub fn token1(mut self, value: TokenCallToken) -> Self {
        self.token1 = Some(value);
        self
    }

    pub fn token_address(mut self, value: Address) -> Self {
        self.token_address = Some(value);
        self
    }

    pub fn win_rate(mut self, value: f64) -> Self {
        self.win_rate = Some(value);
        self
    }

    pub fn wins(mut self, value: i64) -> Self {
        self.wins = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenCallEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ath_market_cap`](TokenCallEntryBuilder::ath_market_cap)
    /// - [`ath_price`](TokenCallEntryBuilder::ath_price)
    /// - [`ath_timestamp`](TokenCallEntryBuilder::ath_timestamp)
    /// - [`call_type`](TokenCallEntryBuilder::call_type)
    /// - [`caller_id`](TokenCallEntryBuilder::caller_id)
    /// - [`caller_name`](TokenCallEntryBuilder::caller_name)
    /// - [`chain`](TokenCallEntryBuilder::chain)
    /// - [`current_price`](TokenCallEntryBuilder::current_price)
    /// - [`initial_market_cap`](TokenCallEntryBuilder::initial_market_cap)
    /// - [`losses`](TokenCallEntryBuilder::losses)
    /// - [`pair_address`](TokenCallEntryBuilder::pair_address)
    /// - [`rugged`](TokenCallEntryBuilder::rugged)
    /// - [`timestamp`](TokenCallEntryBuilder::timestamp)
    /// - [`token0`](TokenCallEntryBuilder::token0)
    /// - [`token1`](TokenCallEntryBuilder::token1)
    /// - [`token_address`](TokenCallEntryBuilder::token_address)
    /// - [`win_rate`](TokenCallEntryBuilder::win_rate)
    /// - [`wins`](TokenCallEntryBuilder::wins)
    pub fn build(self) -> Result<TokenCallEntry, BuildError> {
        Ok(TokenCallEntry {
            ath_market_cap: self
                .ath_market_cap
                .ok_or_else(|| BuildError::missing_field("ath_market_cap"))?,
            ath_price: self
                .ath_price
                .ok_or_else(|| BuildError::missing_field("ath_price"))?,
            ath_timestamp: self
                .ath_timestamp
                .ok_or_else(|| BuildError::missing_field("ath_timestamp"))?,
            call_type: self
                .call_type
                .ok_or_else(|| BuildError::missing_field("call_type"))?,
            caller_id: self
                .caller_id
                .ok_or_else(|| BuildError::missing_field("caller_id"))?,
            caller_name: self
                .caller_name
                .ok_or_else(|| BuildError::missing_field("caller_name"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            current_price: self
                .current_price
                .ok_or_else(|| BuildError::missing_field("current_price"))?,
            initial_market_cap: self
                .initial_market_cap
                .ok_or_else(|| BuildError::missing_field("initial_market_cap"))?,
            losses: self
                .losses
                .ok_or_else(|| BuildError::missing_field("losses"))?,
            multiplier: self.multiplier,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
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
            win_rate: self
                .win_rate
                .ok_or_else(|| BuildError::missing_field("win_rate"))?,
            wins: self.wins.ok_or_else(|| BuildError::missing_field("wins"))?,
        })
    }
}
