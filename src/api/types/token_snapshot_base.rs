pub use crate::prelude::*;

/// Shared market snapshot for a token pair, including token and pair identity, creation time, platform and status, valuation and liquidity, trading statistics, holder metrics, social links, audit results, optional launchpad data, and favourite state.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenSnapshotBase {
    #[serde(flatten)]
    pub platform_info_fields: PlatformInfo,
    #[serde(flatten)]
    pub token_status_flags_fields: TokenStatusFlags,
    /// Safety and trading-risk indicators for the token.
    pub audit: TokenMarketAudit,
    /// Number of times the token was called by a signal channel.
    pub calls: i64,
    /// Independent catalog evidence for display, quote, simulation, and execution support. Each action still requires supported encoding, caller, data, limits, and successful full-route checks. UNKNOWN review alone does not prevent a supported action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capability: Option<TokenSnapshotBaseCapability>,
    /// Chain for the token and pair: `SOL` and `RH`.
    pub chain: TokenSnapshotBaseChain,
    /// Version of the canonical metadata projection for this pool. Apply newer correction snapshots and replace explicit `null` fields to clear retracted facts.
    #[serde(rename = "correctionVersion")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correction_version: Option<i64>,
    /// Elapsed age of the token's creation time, in whole seconds when the response is serialized.
    #[serde(rename = "createdAtAgeSeconds")]
    pub created_at_age_seconds: i64,
    /// Token creation time as a Unix epoch milliseconds.
    #[serde(rename = "createdAtTimestamp")]
    pub created_at_timestamp: i64,
    /// Token creation time as an ISO 8601 timestamp string.
    #[serde(rename = "createdAtTimestampStr")]
    pub created_at_timestamp_str: String,
    /// Physical protocol of the selected pool. This is independent of its current display venue and the token launch origin. A brand label does not select an execution codec or grant execution support.
    #[serde(rename = "executionProtocol")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execution_protocol: Option<TokenSnapshotBaseExecutionProtocol>,
    /// Holder counts and the share of supply each group holds.
    pub holders: TokenMarketHolderInfo,
    /// Whether the authenticated user has favourited the token. Always `false` when the caller is not authenticated.
    #[serde(rename = "isFavourited")]
    pub is_favourited: bool,
    /// Verified launch origin of the selected token. It can remain present when the token trades in a pool at another venue. Null means no canonical origin is available and clears a previous origin.
    #[serde(rename = "launchOrigin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch_origin: Option<TokenSnapshotBaseLaunchOrigin>,
    /// Launchpad and bonding-curve migration data, or `null` when the token has none.
    #[serde(rename = "launchPad")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch_pad: Option<TokenMarketLaunchPad>,
    /// Address of the trading pair or liquidity pool this snapshot describes.
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    /// Review of the selected pool and its components, separate from the token audit and execution capability. Missing observation or review remains UNKNOWN. A review of one pool does not apply to another pool for the same token.
    #[serde(rename = "poolAssessment")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool_assessment: Option<TokenSnapshotBasePoolAssessment>,
    /// Price, market cap, liquidity, supply, and pooled amounts for the pair, with their initial baselines and the change since.
    pub quote: TokenMarketQuote,
    /// Symbol of the pair's quote token. Falls back to the chain's own quote token, such as `SOL` or `WETH`.
    #[serde(rename = "quoteTokenSymbol")]
    pub quote_token_symbol: String,
    /// Social links and scraped social metadata for the token, merged into one set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub socials: Option<TokenSocialData>,
    /// Trading activity totals, plus the 5-minute, 1-hour, 6-hour, and 24-hour windows.
    pub stats: TokenMarketStats,
    /// Theses posted about this token.
    pub theses: i64,
    /// Address of the base token, which is neither the pair address nor the quote token.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
    /// Decimals the token uses on chain. Use it to convert raw amounts to whole tokens.
    #[serde(rename = "tokenDecimals")]
    pub token_decimals: i64,
    /// Human-readable name of the base token in the trading pair.
    #[serde(rename = "tokenName")]
    pub token_name: String,
    /// Ticker symbol of the base token in the trading pair.
    #[serde(rename = "tokenSymbol")]
    pub token_symbol: String,
    /// Tweets that named this token: those in the 7 days before the scanner
    /// started, plus every one since. Not an all-time total.
    pub tweets: i64,
}

impl TokenSnapshotBase {
    pub fn builder() -> TokenSnapshotBaseBuilder {
        <TokenSnapshotBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSnapshotBaseBuilder {
    platform_info_fields: Option<PlatformInfo>,
    token_status_flags_fields: Option<TokenStatusFlags>,
    audit: Option<TokenMarketAudit>,
    calls: Option<i64>,
    capability: Option<TokenSnapshotBaseCapability>,
    chain: Option<TokenSnapshotBaseChain>,
    correction_version: Option<i64>,
    created_at_age_seconds: Option<i64>,
    created_at_timestamp: Option<i64>,
    created_at_timestamp_str: Option<String>,
    execution_protocol: Option<TokenSnapshotBaseExecutionProtocol>,
    holders: Option<TokenMarketHolderInfo>,
    is_favourited: Option<bool>,
    launch_origin: Option<TokenSnapshotBaseLaunchOrigin>,
    launch_pad: Option<TokenMarketLaunchPad>,
    pair_address: Option<String>,
    pool_assessment: Option<TokenSnapshotBasePoolAssessment>,
    quote: Option<TokenMarketQuote>,
    quote_token_symbol: Option<String>,
    socials: Option<TokenSocialData>,
    stats: Option<TokenMarketStats>,
    theses: Option<i64>,
    token_address: Option<String>,
    token_decimals: Option<i64>,
    token_name: Option<String>,
    token_symbol: Option<String>,
    tweets: Option<i64>,
}

impl TokenSnapshotBaseBuilder {
    pub fn platform_info_fields(mut self, value: PlatformInfo) -> Self {
        self.platform_info_fields = Some(value);
        self
    }

    pub fn token_status_flags_fields(mut self, value: TokenStatusFlags) -> Self {
        self.token_status_flags_fields = Some(value);
        self
    }

    pub fn audit(mut self, value: TokenMarketAudit) -> Self {
        self.audit = Some(value);
        self
    }

    pub fn calls(mut self, value: i64) -> Self {
        self.calls = Some(value);
        self
    }

    pub fn capability(mut self, value: TokenSnapshotBaseCapability) -> Self {
        self.capability = Some(value);
        self
    }

    pub fn chain(mut self, value: TokenSnapshotBaseChain) -> Self {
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

    pub fn execution_protocol(mut self, value: TokenSnapshotBaseExecutionProtocol) -> Self {
        self.execution_protocol = Some(value);
        self
    }

    pub fn holders(mut self, value: TokenMarketHolderInfo) -> Self {
        self.holders = Some(value);
        self
    }

    pub fn is_favourited(mut self, value: bool) -> Self {
        self.is_favourited = Some(value);
        self
    }

    pub fn launch_origin(mut self, value: TokenSnapshotBaseLaunchOrigin) -> Self {
        self.launch_origin = Some(value);
        self
    }

    pub fn launch_pad(mut self, value: TokenMarketLaunchPad) -> Self {
        self.launch_pad = Some(value);
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn pool_assessment(mut self, value: TokenSnapshotBasePoolAssessment) -> Self {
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

    pub fn socials(mut self, value: TokenSocialData) -> Self {
        self.socials = Some(value);
        self
    }

    pub fn stats(mut self, value: TokenMarketStats) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn theses(mut self, value: i64) -> Self {
        self.theses = Some(value);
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

    pub fn tweets(mut self, value: i64) -> Self {
        self.tweets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSnapshotBase`].
    /// This method will fail if any of the following fields are not set:
    /// - [`platform_info_fields`](TokenSnapshotBaseBuilder::platform_info_fields)
    /// - [`token_status_flags_fields`](TokenSnapshotBaseBuilder::token_status_flags_fields)
    /// - [`audit`](TokenSnapshotBaseBuilder::audit)
    /// - [`calls`](TokenSnapshotBaseBuilder::calls)
    /// - [`chain`](TokenSnapshotBaseBuilder::chain)
    /// - [`created_at_age_seconds`](TokenSnapshotBaseBuilder::created_at_age_seconds)
    /// - [`created_at_timestamp`](TokenSnapshotBaseBuilder::created_at_timestamp)
    /// - [`created_at_timestamp_str`](TokenSnapshotBaseBuilder::created_at_timestamp_str)
    /// - [`holders`](TokenSnapshotBaseBuilder::holders)
    /// - [`is_favourited`](TokenSnapshotBaseBuilder::is_favourited)
    /// - [`pair_address`](TokenSnapshotBaseBuilder::pair_address)
    /// - [`quote`](TokenSnapshotBaseBuilder::quote)
    /// - [`quote_token_symbol`](TokenSnapshotBaseBuilder::quote_token_symbol)
    /// - [`stats`](TokenSnapshotBaseBuilder::stats)
    /// - [`theses`](TokenSnapshotBaseBuilder::theses)
    /// - [`token_address`](TokenSnapshotBaseBuilder::token_address)
    /// - [`token_decimals`](TokenSnapshotBaseBuilder::token_decimals)
    /// - [`token_name`](TokenSnapshotBaseBuilder::token_name)
    /// - [`token_symbol`](TokenSnapshotBaseBuilder::token_symbol)
    /// - [`tweets`](TokenSnapshotBaseBuilder::tweets)
    pub fn build(self) -> Result<TokenSnapshotBase, BuildError> {
        Ok(TokenSnapshotBase {
            platform_info_fields: self
                .platform_info_fields
                .ok_or_else(|| BuildError::missing_field("platform_info_fields"))?,
            token_status_flags_fields: self
                .token_status_flags_fields
                .ok_or_else(|| BuildError::missing_field("token_status_flags_fields"))?,
            audit: self
                .audit
                .ok_or_else(|| BuildError::missing_field("audit"))?,
            calls: self
                .calls
                .ok_or_else(|| BuildError::missing_field("calls"))?,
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
            holders: self
                .holders
                .ok_or_else(|| BuildError::missing_field("holders"))?,
            is_favourited: self
                .is_favourited
                .ok_or_else(|| BuildError::missing_field("is_favourited"))?,
            launch_origin: self.launch_origin,
            launch_pad: self.launch_pad,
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
            socials: self.socials,
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
            theses: self
                .theses
                .ok_or_else(|| BuildError::missing_field("theses"))?,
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
            tweets: self
                .tweets
                .ok_or_else(|| BuildError::missing_field("tweets"))?,
        })
    }
}
