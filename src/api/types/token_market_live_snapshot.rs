pub use crate::prelude::*;

/// Live market snapshot for a token pair, emitted with TOKEN_PRICE events. It includes pair identity, creation timing, platform and status information, the current quote, and trading statistics.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenMarketLiveSnapshot {
    #[serde(flatten)]
    pub platform_info_fields: PlatformInfo,
    #[serde(flatten)]
    pub token_status_flags_fields: TokenStatusFlags,
    /// Independent catalog evidence for display, quote, simulation, and execution support. Each action still requires supported encoding, caller, data, limits, and successful full-route checks. UNKNOWN review alone does not prevent a supported action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capability: Option<TokenMarketLiveSnapshotCapability>,
    /// Chain on which the token and its trading pair exist: SOL or RH.
    pub chain: TokenMarketLiveSnapshotChain,
    /// Version of the canonical metadata projection for this pool. Apply newer correction snapshots and replace explicit `null` fields to clear retracted facts.
    #[serde(rename = "correctionVersion")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correction_version: Option<i64>,
    /// Nonnegative age of the token pair in whole seconds when the response is produced. Fractional seconds are truncated; negative ages are returned as 0.
    #[serde(rename = "createdAtAgeSeconds")]
    pub created_at_age_seconds: i64,
    /// Creation time of the token pair as a Unix epoch milliseconds.
    #[serde(rename = "createdAtTimestamp")]
    pub created_at_timestamp: i64,
    /// Creation time of the token pair as an ISO 8601 timestamp string, including its UTC offset. It represents the same time as `createdAtTimestamp`.
    #[serde(rename = "createdAtTimestampStr")]
    pub created_at_timestamp_str: String,
    /// Physical protocol of the selected pool. This is independent of its current display venue and the token launch origin. A brand label does not select an execution codec or grant execution support.
    #[serde(rename = "executionProtocol")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execution_protocol: Option<TokenMarketLiveSnapshotExecutionProtocol>,
    /// Verified launch origin of the selected token. It can remain present when the token trades in a pool at another venue. Null means no canonical origin is available and clears a previous origin.
    #[serde(rename = "launchOrigin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch_origin: Option<TokenMarketLiveSnapshotLaunchOrigin>,
    /// Address of the token's trading pair.
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    /// Review of the selected pool and its components, separate from the token audit and execution capability. Missing observation or review remains UNKNOWN. A review of one pool does not apply to another pool for the same token.
    #[serde(rename = "poolAssessment")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool_assessment: Option<TokenMarketLiveSnapshotPoolAssessment>,
    /// Current valuation and liquidity data for the selected token pair, including price, market capitalization, fully diluted value, supply, pooled amounts, initial values, and percentage changes where available.
    pub quote: TokenMarketQuote,
    /// Symbol of the pair's quote token. If the quote token has no symbol, the chain's peg-token symbol is used.
    #[serde(rename = "quoteTokenSymbol")]
    pub quote_token_symbol: String,
    /// Trading statistics for the pair, including aggregate 24-hour volume, buy, sell, and transaction totals, plus statistics for the 5m, 1h, 6h, and 24h periods. Each period includes price change, total, buy, sell, and net volume; buy and sell percentages; transactions, buys, sells, traders, and fees.
    pub stats: TokenMarketStats,
    /// Address of the token this snapshot describes.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
    /// Number of decimal places used for the token's on-chain amount representation. Use this value to interpret raw token amounts.
    #[serde(rename = "tokenDecimals")]
    pub token_decimals: i64,
    /// Human-readable name of the token represented by `tokenAddress`.
    #[serde(rename = "tokenName")]
    pub token_name: String,
    /// Ticker symbol of the quoted token, which is the pair’s base token. Used for display and token identification.
    #[serde(rename = "tokenSymbol")]
    pub token_symbol: String,
}

impl TokenMarketLiveSnapshot {
    pub fn builder() -> TokenMarketLiveSnapshotBuilder {
        <TokenMarketLiveSnapshotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketLiveSnapshotBuilder {
    platform_info_fields: Option<PlatformInfo>,
    token_status_flags_fields: Option<TokenStatusFlags>,
    capability: Option<TokenMarketLiveSnapshotCapability>,
    chain: Option<TokenMarketLiveSnapshotChain>,
    correction_version: Option<i64>,
    created_at_age_seconds: Option<i64>,
    created_at_timestamp: Option<i64>,
    created_at_timestamp_str: Option<String>,
    execution_protocol: Option<TokenMarketLiveSnapshotExecutionProtocol>,
    launch_origin: Option<TokenMarketLiveSnapshotLaunchOrigin>,
    pair_address: Option<String>,
    pool_assessment: Option<TokenMarketLiveSnapshotPoolAssessment>,
    quote: Option<TokenMarketQuote>,
    quote_token_symbol: Option<String>,
    stats: Option<TokenMarketStats>,
    token_address: Option<String>,
    token_decimals: Option<i64>,
    token_name: Option<String>,
    token_symbol: Option<String>,
}

impl TokenMarketLiveSnapshotBuilder {
    pub fn platform_info_fields(mut self, value: PlatformInfo) -> Self {
        self.platform_info_fields = Some(value);
        self
    }

    pub fn token_status_flags_fields(mut self, value: TokenStatusFlags) -> Self {
        self.token_status_flags_fields = Some(value);
        self
    }

    pub fn capability(mut self, value: TokenMarketLiveSnapshotCapability) -> Self {
        self.capability = Some(value);
        self
    }

    pub fn chain(mut self, value: TokenMarketLiveSnapshotChain) -> Self {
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

    pub fn execution_protocol(mut self, value: TokenMarketLiveSnapshotExecutionProtocol) -> Self {
        self.execution_protocol = Some(value);
        self
    }

    pub fn launch_origin(mut self, value: TokenMarketLiveSnapshotLaunchOrigin) -> Self {
        self.launch_origin = Some(value);
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn pool_assessment(mut self, value: TokenMarketLiveSnapshotPoolAssessment) -> Self {
        self.pool_assessment = Some(value);
        self
    }

    pub fn quote(mut self, value: TokenMarketQuote) -> Self {
        self.quote = Some(value);
        self
    }

    pub fn quote_token_symbol(mut self, value: impl Into<String>) -> Self {
        self.quote_token_symbol = Some(value.into());
        self
    }

    pub fn stats(mut self, value: TokenMarketStats) -> Self {
        self.stats = Some(value);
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

    /// Consumes the builder and constructs a [`TokenMarketLiveSnapshot`].
    /// This method will fail if any of the following fields are not set:
    /// - [`platform_info_fields`](TokenMarketLiveSnapshotBuilder::platform_info_fields)
    /// - [`token_status_flags_fields`](TokenMarketLiveSnapshotBuilder::token_status_flags_fields)
    /// - [`chain`](TokenMarketLiveSnapshotBuilder::chain)
    /// - [`created_at_age_seconds`](TokenMarketLiveSnapshotBuilder::created_at_age_seconds)
    /// - [`created_at_timestamp`](TokenMarketLiveSnapshotBuilder::created_at_timestamp)
    /// - [`created_at_timestamp_str`](TokenMarketLiveSnapshotBuilder::created_at_timestamp_str)
    /// - [`pair_address`](TokenMarketLiveSnapshotBuilder::pair_address)
    /// - [`quote`](TokenMarketLiveSnapshotBuilder::quote)
    /// - [`quote_token_symbol`](TokenMarketLiveSnapshotBuilder::quote_token_symbol)
    /// - [`stats`](TokenMarketLiveSnapshotBuilder::stats)
    /// - [`token_address`](TokenMarketLiveSnapshotBuilder::token_address)
    /// - [`token_decimals`](TokenMarketLiveSnapshotBuilder::token_decimals)
    /// - [`token_name`](TokenMarketLiveSnapshotBuilder::token_name)
    /// - [`token_symbol`](TokenMarketLiveSnapshotBuilder::token_symbol)
    pub fn build(self) -> Result<TokenMarketLiveSnapshot, BuildError> {
        Ok(TokenMarketLiveSnapshot {
            platform_info_fields: self
                .platform_info_fields
                .ok_or_else(|| BuildError::missing_field("platform_info_fields"))?,
            token_status_flags_fields: self
                .token_status_flags_fields
                .ok_or_else(|| BuildError::missing_field("token_status_flags_fields"))?,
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
            launch_origin: self.launch_origin,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            pool_assessment: self.pool_assessment,
            quote: self
                .quote
                .ok_or_else(|| BuildError::missing_field("quote"))?,
            quote_token_symbol: self
                .quote_token_symbol
                .ok_or_else(|| BuildError::missing_field("quote_token_symbol"))?,
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_decimals: self
                .token_decimals
                .ok_or_else(|| BuildError::missing_field("token_decimals"))?,
            token_name: self
                .token_name
                .ok_or_else(|| BuildError::missing_field("token_name"))?,
            token_symbol: self
                .token_symbol
                .ok_or_else(|| BuildError::missing_field("token_symbol"))?,
        })
    }
}
