pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScannerPairResponse {
    #[serde(default)]
    pub activity: ScannerActivityStats,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub age: DateTime<FixedOffset>,
    #[serde(rename = "ageSeconds")]
    #[serde(default)]
    pub age_seconds: i64,
    #[serde(rename = "baseTokenSymbol")]
    #[serde(default)]
    pub base_token_symbol: String,
    #[serde(rename = "callCount")]
    #[serde(default)]
    pub call_count: i64,
    pub chain: SupportedChainName,
    pub dex: ScannerDexInfo,
    #[serde(default)]
    pub fdv: StringEncodedDecimal,
    #[serde(default)]
    pub holders: ScannerHolderInfo,
    #[serde(rename = "initialMarketCap")]
    #[serde(default)]
    pub initial_market_cap: StringEncodedDecimal,
    #[serde(rename = "isPumpfunAgent")]
    #[serde(default)]
    pub is_pumpfun_agent: bool,
    #[serde(rename = "isPumpfunMayhem")]
    #[serde(default)]
    pub is_pumpfun_mayhem: bool,
    #[serde(default)]
    pub liquidity: StringEncodedDecimal,
    #[serde(rename = "liquidityChangePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liquidity_change_pct: Option<StringEncodedDecimal>,
    #[serde(rename = "marketCap")]
    #[serde(default)]
    pub market_cap: StringEncodedDecimal,
    #[serde(rename = "mcapChangePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcap_change_pct: Option<StringEncodedDecimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migration: Option<ScannerMigrationInfo>,
    #[serde(rename = "pairAddress")]
    #[serde(default)]
    pub pair_address: String,
    #[serde(default)]
    pub price: StringEncodedDecimal,
    #[serde(rename = "pumpfunCashbackBps")]
    #[serde(default)]
    pub pumpfun_cashback_bps: i64,
    #[serde(default)]
    pub security: ScannerSecurityInfo,
    #[serde(rename = "socialData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_data: Option<serde_json::Value>,
    #[serde(default)]
    pub socials: ScannerSocialsInfo,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: String,
    #[serde(rename = "tokenDecimals")]
    #[serde(default)]
    pub token_decimals: i64,
    #[serde(rename = "tokenImage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_image: Option<String>,
    #[serde(rename = "tokenName")]
    #[serde(default)]
    pub token_name: String,
    #[serde(rename = "tokenSymbol")]
    #[serde(default)]
    pub token_symbol: String,
    #[serde(rename = "totalSupply")]
    #[serde(default)]
    pub total_supply: StringEncodedDecimal,
}

impl ScannerPairResponse {
    pub fn builder() -> ScannerPairResponseBuilder {
        <ScannerPairResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerPairResponseBuilder {
    activity: Option<ScannerActivityStats>,
    age: Option<DateTime<FixedOffset>>,
    age_seconds: Option<i64>,
    base_token_symbol: Option<String>,
    call_count: Option<i64>,
    chain: Option<SupportedChainName>,
    dex: Option<ScannerDexInfo>,
    fdv: Option<StringEncodedDecimal>,
    holders: Option<ScannerHolderInfo>,
    initial_market_cap: Option<StringEncodedDecimal>,
    is_pumpfun_agent: Option<bool>,
    is_pumpfun_mayhem: Option<bool>,
    liquidity: Option<StringEncodedDecimal>,
    liquidity_change_pct: Option<StringEncodedDecimal>,
    market_cap: Option<StringEncodedDecimal>,
    mcap_change_pct: Option<StringEncodedDecimal>,
    migration: Option<ScannerMigrationInfo>,
    pair_address: Option<String>,
    price: Option<StringEncodedDecimal>,
    pumpfun_cashback_bps: Option<i64>,
    security: Option<ScannerSecurityInfo>,
    social_data: Option<serde_json::Value>,
    socials: Option<ScannerSocialsInfo>,
    token_address: Option<String>,
    token_decimals: Option<i64>,
    token_image: Option<String>,
    token_name: Option<String>,
    token_symbol: Option<String>,
    total_supply: Option<StringEncodedDecimal>,
}

impl ScannerPairResponseBuilder {
    pub fn activity(mut self, value: ScannerActivityStats) -> Self {
        self.activity = Some(value);
        self
    }

    pub fn age(mut self, value: DateTime<FixedOffset>) -> Self {
        self.age = Some(value);
        self
    }

    pub fn age_seconds(mut self, value: i64) -> Self {
        self.age_seconds = Some(value);
        self
    }

    pub fn base_token_symbol(mut self, value: impl Into<String>) -> Self {
        self.base_token_symbol = Some(value.into());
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

    pub fn dex(mut self, value: ScannerDexInfo) -> Self {
        self.dex = Some(value);
        self
    }

    pub fn fdv(mut self, value: StringEncodedDecimal) -> Self {
        self.fdv = Some(value);
        self
    }

    pub fn holders(mut self, value: ScannerHolderInfo) -> Self {
        self.holders = Some(value);
        self
    }

    pub fn initial_market_cap(mut self, value: StringEncodedDecimal) -> Self {
        self.initial_market_cap = Some(value);
        self
    }

    pub fn is_pumpfun_agent(mut self, value: bool) -> Self {
        self.is_pumpfun_agent = Some(value);
        self
    }

    pub fn is_pumpfun_mayhem(mut self, value: bool) -> Self {
        self.is_pumpfun_mayhem = Some(value);
        self
    }

    pub fn liquidity(mut self, value: StringEncodedDecimal) -> Self {
        self.liquidity = Some(value);
        self
    }

    pub fn liquidity_change_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.liquidity_change_pct = Some(value);
        self
    }

    pub fn market_cap(mut self, value: StringEncodedDecimal) -> Self {
        self.market_cap = Some(value);
        self
    }

    pub fn mcap_change_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.mcap_change_pct = Some(value);
        self
    }

    pub fn migration(mut self, value: ScannerMigrationInfo) -> Self {
        self.migration = Some(value);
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

    pub fn pumpfun_cashback_bps(mut self, value: i64) -> Self {
        self.pumpfun_cashback_bps = Some(value);
        self
    }

    pub fn security(mut self, value: ScannerSecurityInfo) -> Self {
        self.security = Some(value);
        self
    }

    pub fn social_data(mut self, value: serde_json::Value) -> Self {
        self.social_data = Some(value);
        self
    }

    pub fn socials(mut self, value: ScannerSocialsInfo) -> Self {
        self.socials = Some(value);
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

    pub fn total_supply(mut self, value: StringEncodedDecimal) -> Self {
        self.total_supply = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerPairResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`activity`](ScannerPairResponseBuilder::activity)
    /// - [`age`](ScannerPairResponseBuilder::age)
    /// - [`age_seconds`](ScannerPairResponseBuilder::age_seconds)
    /// - [`base_token_symbol`](ScannerPairResponseBuilder::base_token_symbol)
    /// - [`call_count`](ScannerPairResponseBuilder::call_count)
    /// - [`chain`](ScannerPairResponseBuilder::chain)
    /// - [`dex`](ScannerPairResponseBuilder::dex)
    /// - [`fdv`](ScannerPairResponseBuilder::fdv)
    /// - [`holders`](ScannerPairResponseBuilder::holders)
    /// - [`initial_market_cap`](ScannerPairResponseBuilder::initial_market_cap)
    /// - [`is_pumpfun_agent`](ScannerPairResponseBuilder::is_pumpfun_agent)
    /// - [`is_pumpfun_mayhem`](ScannerPairResponseBuilder::is_pumpfun_mayhem)
    /// - [`liquidity`](ScannerPairResponseBuilder::liquidity)
    /// - [`market_cap`](ScannerPairResponseBuilder::market_cap)
    /// - [`pair_address`](ScannerPairResponseBuilder::pair_address)
    /// - [`price`](ScannerPairResponseBuilder::price)
    /// - [`pumpfun_cashback_bps`](ScannerPairResponseBuilder::pumpfun_cashback_bps)
    /// - [`security`](ScannerPairResponseBuilder::security)
    /// - [`socials`](ScannerPairResponseBuilder::socials)
    /// - [`token_address`](ScannerPairResponseBuilder::token_address)
    /// - [`token_decimals`](ScannerPairResponseBuilder::token_decimals)
    /// - [`token_name`](ScannerPairResponseBuilder::token_name)
    /// - [`token_symbol`](ScannerPairResponseBuilder::token_symbol)
    /// - [`total_supply`](ScannerPairResponseBuilder::total_supply)
    pub fn build(self) -> Result<ScannerPairResponse, BuildError> {
        Ok(ScannerPairResponse {
            activity: self
                .activity
                .ok_or_else(|| BuildError::missing_field("activity"))?,
            age: self.age.ok_or_else(|| BuildError::missing_field("age"))?,
            age_seconds: self
                .age_seconds
                .ok_or_else(|| BuildError::missing_field("age_seconds"))?,
            base_token_symbol: self
                .base_token_symbol
                .ok_or_else(|| BuildError::missing_field("base_token_symbol"))?,
            call_count: self
                .call_count
                .ok_or_else(|| BuildError::missing_field("call_count"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            dex: self.dex.ok_or_else(|| BuildError::missing_field("dex"))?,
            fdv: self.fdv.ok_or_else(|| BuildError::missing_field("fdv"))?,
            holders: self
                .holders
                .ok_or_else(|| BuildError::missing_field("holders"))?,
            initial_market_cap: self
                .initial_market_cap
                .ok_or_else(|| BuildError::missing_field("initial_market_cap"))?,
            is_pumpfun_agent: self
                .is_pumpfun_agent
                .ok_or_else(|| BuildError::missing_field("is_pumpfun_agent"))?,
            is_pumpfun_mayhem: self
                .is_pumpfun_mayhem
                .ok_or_else(|| BuildError::missing_field("is_pumpfun_mayhem"))?,
            liquidity: self
                .liquidity
                .ok_or_else(|| BuildError::missing_field("liquidity"))?,
            liquidity_change_pct: self.liquidity_change_pct,
            market_cap: self
                .market_cap
                .ok_or_else(|| BuildError::missing_field("market_cap"))?,
            mcap_change_pct: self.mcap_change_pct,
            migration: self.migration,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            price: self
                .price
                .ok_or_else(|| BuildError::missing_field("price"))?,
            pumpfun_cashback_bps: self
                .pumpfun_cashback_bps
                .ok_or_else(|| BuildError::missing_field("pumpfun_cashback_bps"))?,
            security: self
                .security
                .ok_or_else(|| BuildError::missing_field("security"))?,
            social_data: self.social_data,
            socials: self
                .socials
                .ok_or_else(|| BuildError::missing_field("socials"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_decimals: self
                .token_decimals
                .ok_or_else(|| BuildError::missing_field("token_decimals"))?,
            token_image: self.token_image,
            token_name: self
                .token_name
                .ok_or_else(|| BuildError::missing_field("token_name"))?,
            token_symbol: self
                .token_symbol
                .ok_or_else(|| BuildError::missing_field("token_symbol"))?,
            total_supply: self
                .total_supply
                .ok_or_else(|| BuildError::missing_field("total_supply"))?,
        })
    }
}
