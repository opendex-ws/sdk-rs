pub use crate::prelude::*;

/// Market data for a token pair, including its chain, token identities, quoted prices, liquidity, 24-hour USD volume, pair-selection status, and age.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenPairMarket {
    #[serde(flatten)]
    pub platform_info_fields: PlatformInfo,
    /// Address of the pair's base token.
    #[serde(rename = "baseTokenAddress")]
    pub base_token_address: String,
    /// Decimals the base token uses on chain.
    #[serde(rename = "baseTokenDecimals")]
    pub base_token_decimals: i64,
    /// Human-readable name of the pair's base token.
    #[serde(rename = "baseTokenName")]
    pub base_token_name: String,
    /// Ticker symbol of the pair's base token.
    #[serde(rename = "baseTokenSymbol")]
    pub base_token_symbol: String,
    /// Independent catalog evidence for display, quote, simulation, and execution support. Each action still requires supported encoding, caller, data, limits, and successful full-route checks. UNKNOWN review alone does not prevent a supported action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capability: Option<TokenPairMarketCapability>,
    /// Chain containing the trading pair: SOL or RH.
    pub chain: TokenPairMarketChain,
    /// Version of the canonical metadata projection for this pool. Apply newer correction snapshots and replace explicit `null` fields to clear retracted facts.
    #[serde(rename = "correctionVersion")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correction_version: Option<i64>,
    /// Non-negative age of the pair in whole seconds when the response is generated. A creation timestamp in the future is reported as `0`.
    #[serde(rename = "createdAtAgeSeconds")]
    pub created_at_age_seconds: i64,
    /// Pair creation time as a Unix epoch milliseconds.
    #[serde(rename = "createdAtTimestamp")]
    pub created_at_timestamp: i64,
    /// Pair creation time as an ISO 8601 timestamp string.
    #[serde(rename = "createdAtTimestampStr")]
    pub created_at_timestamp_str: String,
    /// Physical protocol of the selected pool. This is independent of its current display venue and the token launch origin. A brand label does not select an execution codec or grant execution support.
    #[serde(rename = "executionProtocol")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execution_protocol: Option<TokenPairMarketExecutionProtocol>,
    /// Whether this is the pair the request resolved to, meaning the token's main pair or the one asked for. Results are ordered by liquidity, not by this flag.
    #[serde(rename = "isBestPair")]
    pub is_best_pair: bool,
    /// Verified launch origin of the selected token. It can remain present when the token trades in a pool at another venue. Null means no canonical origin is available and clears a previous origin.
    #[serde(rename = "launchOrigin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch_origin: Option<TokenPairMarketLaunchOrigin>,
    /// Liquidity expressed in the chain’s native or the pair’s quote-token unit.
    #[serde(rename = "liquidityNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub liquidity_native: f64,
    /// Exact decimal string for `liquidityNative`.
    #[serde(rename = "liquidityNativeStr")]
    pub liquidity_native_str: String,
    /// Current total liquidity in USD.
    #[serde(rename = "liquidityUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub liquidity_usd: f64,
    /// Exact decimal string for `liquidityUsd`.
    #[serde(rename = "liquidityUsdStr")]
    pub liquidity_usd_str: String,
    /// Address of the trading pair.
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    /// Review of the selected pool and its components, separate from the token audit and execution capability. Missing observation or review remains UNKNOWN. A review of one pool does not apply to another pool for the same token.
    #[serde(rename = "poolAssessment")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool_assessment: Option<TokenPairMarketPoolAssessment>,
    /// Current price of one base token in the pair's native or quote-token currency.
    #[serde(rename = "priceNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub price_native: f64,
    /// Exact decimal string for `priceNative`.
    #[serde(rename = "priceNativeStr")]
    pub price_native_str: String,
    /// Current price of one base token in USD.
    #[serde(rename = "priceUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub price_usd: f64,
    /// Exact decimal string for `priceUsd`.
    #[serde(rename = "priceUsdStr")]
    pub price_usd_str: String,
    /// Address of the pair's quote token.
    #[serde(rename = "quoteTokenAddress")]
    pub quote_token_address: String,
    /// Decimals the quote token uses on chain.
    #[serde(rename = "quoteTokenDecimals")]
    pub quote_token_decimals: i64,
    /// Ticker symbol of the token used to quote prices in this pair.
    #[serde(rename = "quoteTokenSymbol")]
    pub quote_token_symbol: String,
    /// Total trading volume for this pair over the last 24 hours, in USD.
    #[serde(rename = "volume24hUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub volume24h_usd: f64,
    /// Exact decimal string for `volume24hUsd`.
    #[serde(rename = "volume24hUsdStr")]
    pub volume24h_usd_str: String,
}

impl TokenPairMarket {
    pub fn builder() -> TokenPairMarketBuilder {
        <TokenPairMarketBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenPairMarketBuilder {
    platform_info_fields: Option<PlatformInfo>,
    base_token_address: Option<String>,
    base_token_decimals: Option<i64>,
    base_token_name: Option<String>,
    base_token_symbol: Option<String>,
    capability: Option<TokenPairMarketCapability>,
    chain: Option<TokenPairMarketChain>,
    correction_version: Option<i64>,
    created_at_age_seconds: Option<i64>,
    created_at_timestamp: Option<i64>,
    created_at_timestamp_str: Option<String>,
    execution_protocol: Option<TokenPairMarketExecutionProtocol>,
    is_best_pair: Option<bool>,
    launch_origin: Option<TokenPairMarketLaunchOrigin>,
    liquidity_native: Option<f64>,
    liquidity_native_str: Option<String>,
    liquidity_usd: Option<f64>,
    liquidity_usd_str: Option<String>,
    pair_address: Option<String>,
    pool_assessment: Option<TokenPairMarketPoolAssessment>,
    price_native: Option<f64>,
    price_native_str: Option<String>,
    price_usd: Option<f64>,
    price_usd_str: Option<String>,
    quote_token_address: Option<String>,
    quote_token_decimals: Option<i64>,
    quote_token_symbol: Option<String>,
    volume24h_usd: Option<f64>,
    volume24h_usd_str: Option<String>,
}

impl TokenPairMarketBuilder {
    pub fn platform_info_fields(mut self, value: PlatformInfo) -> Self {
        self.platform_info_fields = Some(value);
        self
    }

    pub fn base_token_address(mut self, value: impl Into<String>) -> Self {
        self.base_token_address = Some(value.into());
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

    pub fn capability(mut self, value: TokenPairMarketCapability) -> Self {
        self.capability = Some(value);
        self
    }

    pub fn chain(mut self, value: TokenPairMarketChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn correction_version(mut self, value: i64) -> Self {
        self.correction_version = Some(value);
        self
    }

    pub fn created_at_age_seconds(mut self, value: i64) -> Self {
        self.created_at_age_seconds = Some(value);
        self
    }

    pub fn created_at_timestamp(mut self, value: i64) -> Self {
        self.created_at_timestamp = Some(value);
        self
    }

    pub fn created_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.created_at_timestamp_str = Some(value.into());
        self
    }

    pub fn execution_protocol(mut self, value: TokenPairMarketExecutionProtocol) -> Self {
        self.execution_protocol = Some(value);
        self
    }

    pub fn is_best_pair(mut self, value: bool) -> Self {
        self.is_best_pair = Some(value);
        self
    }

    pub fn launch_origin(mut self, value: TokenPairMarketLaunchOrigin) -> Self {
        self.launch_origin = Some(value);
        self
    }

    pub fn liquidity_native(mut self, value: f64) -> Self {
        self.liquidity_native = Some(value);
        self
    }

    pub fn liquidity_native_str(mut self, value: impl Into<String>) -> Self {
        self.liquidity_native_str = Some(value.into());
        self
    }

    pub fn liquidity_usd(mut self, value: f64) -> Self {
        self.liquidity_usd = Some(value);
        self
    }

    pub fn liquidity_usd_str(mut self, value: impl Into<String>) -> Self {
        self.liquidity_usd_str = Some(value.into());
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn pool_assessment(mut self, value: TokenPairMarketPoolAssessment) -> Self {
        self.pool_assessment = Some(value);
        self
    }

    pub fn price_native(mut self, value: f64) -> Self {
        self.price_native = Some(value);
        self
    }

    pub fn price_native_str(mut self, value: impl Into<String>) -> Self {
        self.price_native_str = Some(value.into());
        self
    }

    pub fn price_usd(mut self, value: f64) -> Self {
        self.price_usd = Some(value);
        self
    }

    pub fn price_usd_str(mut self, value: impl Into<String>) -> Self {
        self.price_usd_str = Some(value.into());
        self
    }

    pub fn quote_token_address(mut self, value: impl Into<String>) -> Self {
        self.quote_token_address = Some(value.into());
        self
    }

    pub fn quote_token_decimals(mut self, value: i64) -> Self {
        self.quote_token_decimals = Some(value);
        self
    }

    pub fn quote_token_symbol(mut self, value: impl Into<String>) -> Self {
        self.quote_token_symbol = Some(value.into());
        self
    }

    pub fn volume24h_usd(mut self, value: f64) -> Self {
        self.volume24h_usd = Some(value);
        self
    }

    pub fn volume24h_usd_str(mut self, value: impl Into<String>) -> Self {
        self.volume24h_usd_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenPairMarket`].
    /// This method will fail if any of the following fields are not set:
    /// - [`platform_info_fields`](TokenPairMarketBuilder::platform_info_fields)
    /// - [`base_token_address`](TokenPairMarketBuilder::base_token_address)
    /// - [`base_token_decimals`](TokenPairMarketBuilder::base_token_decimals)
    /// - [`base_token_name`](TokenPairMarketBuilder::base_token_name)
    /// - [`base_token_symbol`](TokenPairMarketBuilder::base_token_symbol)
    /// - [`chain`](TokenPairMarketBuilder::chain)
    /// - [`created_at_age_seconds`](TokenPairMarketBuilder::created_at_age_seconds)
    /// - [`created_at_timestamp`](TokenPairMarketBuilder::created_at_timestamp)
    /// - [`created_at_timestamp_str`](TokenPairMarketBuilder::created_at_timestamp_str)
    /// - [`is_best_pair`](TokenPairMarketBuilder::is_best_pair)
    /// - [`liquidity_native`](TokenPairMarketBuilder::liquidity_native)
    /// - [`liquidity_native_str`](TokenPairMarketBuilder::liquidity_native_str)
    /// - [`liquidity_usd`](TokenPairMarketBuilder::liquidity_usd)
    /// - [`liquidity_usd_str`](TokenPairMarketBuilder::liquidity_usd_str)
    /// - [`pair_address`](TokenPairMarketBuilder::pair_address)
    /// - [`price_native`](TokenPairMarketBuilder::price_native)
    /// - [`price_native_str`](TokenPairMarketBuilder::price_native_str)
    /// - [`price_usd`](TokenPairMarketBuilder::price_usd)
    /// - [`price_usd_str`](TokenPairMarketBuilder::price_usd_str)
    /// - [`quote_token_address`](TokenPairMarketBuilder::quote_token_address)
    /// - [`quote_token_decimals`](TokenPairMarketBuilder::quote_token_decimals)
    /// - [`quote_token_symbol`](TokenPairMarketBuilder::quote_token_symbol)
    /// - [`volume24h_usd`](TokenPairMarketBuilder::volume24h_usd)
    /// - [`volume24h_usd_str`](TokenPairMarketBuilder::volume24h_usd_str)
    pub fn build(self) -> Result<TokenPairMarket, BuildError> {
        Ok(TokenPairMarket {
            platform_info_fields: self
                .platform_info_fields
                .ok_or_else(|| BuildError::missing_field("platform_info_fields"))?,
            base_token_address: self
                .base_token_address
                .ok_or_else(|| BuildError::missing_field("base_token_address"))?,
            base_token_decimals: self
                .base_token_decimals
                .ok_or_else(|| BuildError::missing_field("base_token_decimals"))?,
            base_token_name: self
                .base_token_name
                .ok_or_else(|| BuildError::missing_field("base_token_name"))?,
            base_token_symbol: self
                .base_token_symbol
                .ok_or_else(|| BuildError::missing_field("base_token_symbol"))?,
            capability: self.capability,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            correction_version: self.correction_version,
            created_at_age_seconds: self
                .created_at_age_seconds
                .ok_or_else(|| BuildError::missing_field("created_at_age_seconds"))?,
            created_at_timestamp: self
                .created_at_timestamp
                .ok_or_else(|| BuildError::missing_field("created_at_timestamp"))?,
            created_at_timestamp_str: self
                .created_at_timestamp_str
                .ok_or_else(|| BuildError::missing_field("created_at_timestamp_str"))?,
            execution_protocol: self.execution_protocol,
            is_best_pair: self
                .is_best_pair
                .ok_or_else(|| BuildError::missing_field("is_best_pair"))?,
            launch_origin: self.launch_origin,
            liquidity_native: self
                .liquidity_native
                .ok_or_else(|| BuildError::missing_field("liquidity_native"))?,
            liquidity_native_str: self
                .liquidity_native_str
                .ok_or_else(|| BuildError::missing_field("liquidity_native_str"))?,
            liquidity_usd: self
                .liquidity_usd
                .ok_or_else(|| BuildError::missing_field("liquidity_usd"))?,
            liquidity_usd_str: self
                .liquidity_usd_str
                .ok_or_else(|| BuildError::missing_field("liquidity_usd_str"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            pool_assessment: self.pool_assessment,
            price_native: self
                .price_native
                .ok_or_else(|| BuildError::missing_field("price_native"))?,
            price_native_str: self
                .price_native_str
                .ok_or_else(|| BuildError::missing_field("price_native_str"))?,
            price_usd: self
                .price_usd
                .ok_or_else(|| BuildError::missing_field("price_usd"))?,
            price_usd_str: self
                .price_usd_str
                .ok_or_else(|| BuildError::missing_field("price_usd_str"))?,
            quote_token_address: self
                .quote_token_address
                .ok_or_else(|| BuildError::missing_field("quote_token_address"))?,
            quote_token_decimals: self
                .quote_token_decimals
                .ok_or_else(|| BuildError::missing_field("quote_token_decimals"))?,
            quote_token_symbol: self
                .quote_token_symbol
                .ok_or_else(|| BuildError::missing_field("quote_token_symbol"))?,
            volume24h_usd: self
                .volume24h_usd
                .ok_or_else(|| BuildError::missing_field("volume24h_usd"))?,
            volume24h_usd_str: self
                .volume24h_usd_str
                .ok_or_else(|| BuildError::missing_field("volume24h_usd_str"))?,
        })
    }
}
