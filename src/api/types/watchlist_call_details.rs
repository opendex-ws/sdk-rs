pub use crate::prelude::*;

/// Identifies the token pair and reports its status, current and call-time market data, since-call all-time highs, performance multipliers, and call and price-observation timestamps.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WatchlistCallDetails {
    #[serde(flatten)]
    pub token_status_flags_fields: TokenStatusFlags,
    #[serde(flatten)]
    pub token_market_valuation_fields: TokenMarketValuation,
    #[serde(flatten)]
    pub watchlist_call_ath_fields: WatchlistCallAth,
    /// Address of the traded base token.
    #[serde(rename = "baseTokenAddress")]
    pub base_token_address: String,
    /// Chain containing the base token: `SOL` and `RH`.
    #[serde(rename = "baseTokenChain")]
    pub base_token_chain: WatchlistCallDetailsBaseTokenChain,
    /// Decimals the base token uses on chain.
    #[serde(rename = "baseTokenDecimals")]
    pub base_token_decimals: i64,
    /// Human-readable name of the base token.
    #[serde(rename = "baseTokenName")]
    pub base_token_name: String,
    /// Ticker symbol of the base token.
    #[serde(rename = "baseTokenSymbol")]
    pub base_token_symbol: String,
    /// How long ago the call was made.
    #[serde(rename = "calledAtAgeSeconds")]
    pub called_at_age_seconds: i64,
    /// Time of the watchlist call as Unix epoch milliseconds.
    #[serde(rename = "calledAtTimestamp")]
    pub called_at_timestamp: i64,
    /// ISO 8601 representation of the watchlist call time.
    #[serde(rename = "calledAtTimestampStr")]
    pub called_at_timestamp_str: String,
    /// Chain where the trading pair is located: `SOL` and `RH`.
    pub chain: WatchlistCallDetailsChain,
    /// Market cap now, divided by market cap when the call was made. `2` means it doubled.
    #[serde(rename = "currentMultiplier")]
    #[serde(with = "crate::core::number_serializers")]
    pub current_multiplier: f64,
    #[serde(rename = "devAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_address: Option<Address>,
    /// Market capitalization when the call was made.
    #[serde(rename = "marketCapAtCallNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub market_cap_at_call_native: f64,
    /// Exact decimal string for `marketCapAtCallNative`.
    #[serde(rename = "marketCapAtCallNativeStr")]
    pub market_cap_at_call_native_str: String,
    /// Market capitalization when the call was made, in USD.
    #[serde(rename = "marketCapAtCallUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub market_cap_at_call_usd: f64,
    /// Exact decimal string for `marketCapAtCallUsd`.
    #[serde(rename = "marketCapAtCallUsdStr")]
    pub market_cap_at_call_usd_str: String,
    /// Address of the trading pair.
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    /// How long ago the price was observed.
    #[serde(rename = "priceObservedAtAgeSeconds")]
    pub price_observed_at_age_seconds: i64,
    /// When the observed price was recorded.
    #[serde(rename = "priceObservedAtTimestamp")]
    pub price_observed_at_timestamp: i64,
    /// ISO 8601 representation of the time at which the observed price was recorded.
    #[serde(rename = "priceObservedAtTimestampStr")]
    pub price_observed_at_timestamp_str: String,
    /// Address of the token the base token is priced in.
    #[serde(rename = "quoteTokenAddress")]
    pub quote_token_address: String,
    /// Chain containing the quote token: `SOL` and `RH`.
    #[serde(rename = "quoteTokenChain")]
    pub quote_token_chain: WatchlistCallDetailsQuoteTokenChain,
    /// Decimals the quote token uses on chain.
    #[serde(rename = "quoteTokenDecimals")]
    pub quote_token_decimals: i64,
    /// Human-readable name of the quote token used by the trading pair.
    #[serde(rename = "quoteTokenName")]
    pub quote_token_name: String,
    /// Ticker symbol of the quote token used by the trading pair.
    #[serde(rename = "quoteTokenSymbol")]
    pub quote_token_symbol: String,
}

impl WatchlistCallDetails {
    pub fn builder() -> WatchlistCallDetailsBuilder {
        <WatchlistCallDetailsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistCallDetailsBuilder {
    token_status_flags_fields: Option<TokenStatusFlags>,
    token_market_valuation_fields: Option<TokenMarketValuation>,
    watchlist_call_ath_fields: Option<WatchlistCallAth>,
    base_token_address: Option<String>,
    base_token_chain: Option<WatchlistCallDetailsBaseTokenChain>,
    base_token_decimals: Option<i64>,
    base_token_name: Option<String>,
    base_token_symbol: Option<String>,
    called_at_age_seconds: Option<i64>,
    called_at_timestamp: Option<i64>,
    called_at_timestamp_str: Option<String>,
    chain: Option<WatchlistCallDetailsChain>,
    current_multiplier: Option<f64>,
    dev_address: Option<Address>,
    market_cap_at_call_native: Option<f64>,
    market_cap_at_call_native_str: Option<String>,
    market_cap_at_call_usd: Option<f64>,
    market_cap_at_call_usd_str: Option<String>,
    pair_address: Option<String>,
    price_observed_at_age_seconds: Option<i64>,
    price_observed_at_timestamp: Option<i64>,
    price_observed_at_timestamp_str: Option<String>,
    quote_token_address: Option<String>,
    quote_token_chain: Option<WatchlistCallDetailsQuoteTokenChain>,
    quote_token_decimals: Option<i64>,
    quote_token_name: Option<String>,
    quote_token_symbol: Option<String>,
}

impl WatchlistCallDetailsBuilder {
    pub fn token_status_flags_fields(mut self, value: TokenStatusFlags) -> Self {
        self.token_status_flags_fields = Some(value);
        self
    }

    pub fn token_market_valuation_fields(mut self, value: TokenMarketValuation) -> Self {
        self.token_market_valuation_fields = Some(value);
        self
    }

    pub fn watchlist_call_ath_fields(mut self, value: WatchlistCallAth) -> Self {
        self.watchlist_call_ath_fields = Some(value);
        self
    }

    pub fn base_token_address(mut self, value: impl Into<String>) -> Self {
        self.base_token_address = Some(value.into());
        self
    }

    pub fn base_token_chain(mut self, value: WatchlistCallDetailsBaseTokenChain) -> Self {
        self.base_token_chain = Some(value);
        self
    }

    pub fn base_token_decimals(mut self, value: i64) -> Self {
        self.base_token_decimals = Some(value);
        self
    }

    pub fn base_token_name(mut self, value: impl Into<String>) -> Self {
        self.base_token_name = Some(value.into());
        self
    }

    pub fn base_token_symbol(mut self, value: impl Into<String>) -> Self {
        self.base_token_symbol = Some(value.into());
        self
    }

    pub fn called_at_age_seconds(mut self, value: i64) -> Self {
        self.called_at_age_seconds = Some(value);
        self
    }

    pub fn called_at_timestamp(mut self, value: i64) -> Self {
        self.called_at_timestamp = Some(value);
        self
    }

    pub fn called_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.called_at_timestamp_str = Some(value.into());
        self
    }

    pub fn chain(mut self, value: WatchlistCallDetailsChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn current_multiplier(mut self, value: f64) -> Self {
        self.current_multiplier = Some(value);
        self
    }

    pub fn dev_address(mut self, value: Address) -> Self {
        self.dev_address = Some(value);
        self
    }

    pub fn market_cap_at_call_native(mut self, value: f64) -> Self {
        self.market_cap_at_call_native = Some(value);
        self
    }

    pub fn market_cap_at_call_native_str(mut self, value: impl Into<String>) -> Self {
        self.market_cap_at_call_native_str = Some(value.into());
        self
    }

    pub fn market_cap_at_call_usd(mut self, value: f64) -> Self {
        self.market_cap_at_call_usd = Some(value);
        self
    }

    pub fn market_cap_at_call_usd_str(mut self, value: impl Into<String>) -> Self {
        self.market_cap_at_call_usd_str = Some(value.into());
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn price_observed_at_age_seconds(mut self, value: i64) -> Self {
        self.price_observed_at_age_seconds = Some(value);
        self
    }

    pub fn price_observed_at_timestamp(mut self, value: i64) -> Self {
        self.price_observed_at_timestamp = Some(value);
        self
    }

    pub fn price_observed_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.price_observed_at_timestamp_str = Some(value.into());
        self
    }

    pub fn quote_token_address(mut self, value: impl Into<String>) -> Self {
        self.quote_token_address = Some(value.into());
        self
    }

    pub fn quote_token_chain(mut self, value: WatchlistCallDetailsQuoteTokenChain) -> Self {
        self.quote_token_chain = Some(value);
        self
    }

    pub fn quote_token_decimals(mut self, value: i64) -> Self {
        self.quote_token_decimals = Some(value);
        self
    }

    pub fn quote_token_name(mut self, value: impl Into<String>) -> Self {
        self.quote_token_name = Some(value.into());
        self
    }

    pub fn quote_token_symbol(mut self, value: impl Into<String>) -> Self {
        self.quote_token_symbol = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WatchlistCallDetails`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_status_flags_fields`](WatchlistCallDetailsBuilder::token_status_flags_fields)
    /// - [`token_market_valuation_fields`](WatchlistCallDetailsBuilder::token_market_valuation_fields)
    /// - [`watchlist_call_ath_fields`](WatchlistCallDetailsBuilder::watchlist_call_ath_fields)
    /// - [`base_token_address`](WatchlistCallDetailsBuilder::base_token_address)
    /// - [`base_token_chain`](WatchlistCallDetailsBuilder::base_token_chain)
    /// - [`base_token_decimals`](WatchlistCallDetailsBuilder::base_token_decimals)
    /// - [`base_token_name`](WatchlistCallDetailsBuilder::base_token_name)
    /// - [`base_token_symbol`](WatchlistCallDetailsBuilder::base_token_symbol)
    /// - [`called_at_age_seconds`](WatchlistCallDetailsBuilder::called_at_age_seconds)
    /// - [`called_at_timestamp`](WatchlistCallDetailsBuilder::called_at_timestamp)
    /// - [`called_at_timestamp_str`](WatchlistCallDetailsBuilder::called_at_timestamp_str)
    /// - [`chain`](WatchlistCallDetailsBuilder::chain)
    /// - [`current_multiplier`](WatchlistCallDetailsBuilder::current_multiplier)
    /// - [`market_cap_at_call_native`](WatchlistCallDetailsBuilder::market_cap_at_call_native)
    /// - [`market_cap_at_call_native_str`](WatchlistCallDetailsBuilder::market_cap_at_call_native_str)
    /// - [`market_cap_at_call_usd`](WatchlistCallDetailsBuilder::market_cap_at_call_usd)
    /// - [`market_cap_at_call_usd_str`](WatchlistCallDetailsBuilder::market_cap_at_call_usd_str)
    /// - [`pair_address`](WatchlistCallDetailsBuilder::pair_address)
    /// - [`price_observed_at_age_seconds`](WatchlistCallDetailsBuilder::price_observed_at_age_seconds)
    /// - [`price_observed_at_timestamp`](WatchlistCallDetailsBuilder::price_observed_at_timestamp)
    /// - [`price_observed_at_timestamp_str`](WatchlistCallDetailsBuilder::price_observed_at_timestamp_str)
    /// - [`quote_token_address`](WatchlistCallDetailsBuilder::quote_token_address)
    /// - [`quote_token_chain`](WatchlistCallDetailsBuilder::quote_token_chain)
    /// - [`quote_token_decimals`](WatchlistCallDetailsBuilder::quote_token_decimals)
    /// - [`quote_token_name`](WatchlistCallDetailsBuilder::quote_token_name)
    /// - [`quote_token_symbol`](WatchlistCallDetailsBuilder::quote_token_symbol)
    pub fn build(self) -> Result<WatchlistCallDetails, BuildError> {
        Ok(WatchlistCallDetails {
            token_status_flags_fields: self
                .token_status_flags_fields
                .ok_or_else(|| BuildError::missing_field("token_status_flags_fields"))?,
            token_market_valuation_fields: self
                .token_market_valuation_fields
                .ok_or_else(|| BuildError::missing_field("token_market_valuation_fields"))?,
            watchlist_call_ath_fields: self
                .watchlist_call_ath_fields
                .ok_or_else(|| BuildError::missing_field("watchlist_call_ath_fields"))?,
            base_token_address: self
                .base_token_address
                .ok_or_else(|| BuildError::missing_field("base_token_address"))?,
            base_token_chain: self
                .base_token_chain
                .ok_or_else(|| BuildError::missing_field("base_token_chain"))?,
            base_token_decimals: self
                .base_token_decimals
                .ok_or_else(|| BuildError::missing_field("base_token_decimals"))?,
            base_token_name: self
                .base_token_name
                .ok_or_else(|| BuildError::missing_field("base_token_name"))?,
            base_token_symbol: self
                .base_token_symbol
                .ok_or_else(|| BuildError::missing_field("base_token_symbol"))?,
            called_at_age_seconds: self
                .called_at_age_seconds
                .ok_or_else(|| BuildError::missing_field("called_at_age_seconds"))?,
            called_at_timestamp: self
                .called_at_timestamp
                .ok_or_else(|| BuildError::missing_field("called_at_timestamp"))?,
            called_at_timestamp_str: self
                .called_at_timestamp_str
                .ok_or_else(|| BuildError::missing_field("called_at_timestamp_str"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            current_multiplier: self
                .current_multiplier
                .ok_or_else(|| BuildError::missing_field("current_multiplier"))?,
            dev_address: self.dev_address,
            market_cap_at_call_native: self
                .market_cap_at_call_native
                .ok_or_else(|| BuildError::missing_field("market_cap_at_call_native"))?,
            market_cap_at_call_native_str: self
                .market_cap_at_call_native_str
                .ok_or_else(|| BuildError::missing_field("market_cap_at_call_native_str"))?,
            market_cap_at_call_usd: self
                .market_cap_at_call_usd
                .ok_or_else(|| BuildError::missing_field("market_cap_at_call_usd"))?,
            market_cap_at_call_usd_str: self
                .market_cap_at_call_usd_str
                .ok_or_else(|| BuildError::missing_field("market_cap_at_call_usd_str"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            price_observed_at_age_seconds: self
                .price_observed_at_age_seconds
                .ok_or_else(|| BuildError::missing_field("price_observed_at_age_seconds"))?,
            price_observed_at_timestamp: self
                .price_observed_at_timestamp
                .ok_or_else(|| BuildError::missing_field("price_observed_at_timestamp"))?,
            price_observed_at_timestamp_str: self
                .price_observed_at_timestamp_str
                .ok_or_else(|| BuildError::missing_field("price_observed_at_timestamp_str"))?,
            quote_token_address: self
                .quote_token_address
                .ok_or_else(|| BuildError::missing_field("quote_token_address"))?,
            quote_token_chain: self
                .quote_token_chain
                .ok_or_else(|| BuildError::missing_field("quote_token_chain"))?,
            quote_token_decimals: self
                .quote_token_decimals
                .ok_or_else(|| BuildError::missing_field("quote_token_decimals"))?,
            quote_token_name: self
                .quote_token_name
                .ok_or_else(|| BuildError::missing_field("quote_token_name"))?,
            quote_token_symbol: self
                .quote_token_symbol
                .ok_or_else(|| BuildError::missing_field("quote_token_symbol"))?,
        })
    }
}
