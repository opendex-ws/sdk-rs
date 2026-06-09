pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenInfoResponse {
    #[serde(rename = "ageSeconds")]
    #[serde(default)]
    pub age_seconds: i64,
    #[serde(default)]
    pub ath: StringEncodedDecimal,
    #[serde(rename = "athMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ath_multiplier: Option<StringEncodedDecimal>,
    #[serde(rename = "autoSlippage")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub auto_slippage: f64,
    #[serde(default)]
    pub diff1h: StringEncodedDecimal,
    #[serde(default)]
    pub diff24h: StringEncodedDecimal,
    #[serde(default)]
    pub diff5m: StringEncodedDecimal,
    #[serde(default)]
    pub diff6h: StringEncodedDecimal,
    #[serde(rename = "isFavourited")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_favourited: Option<bool>,
    #[serde(default)]
    pub liquidity: StringEncodedDecimal,
    #[serde(rename = "liquidityInitial")]
    #[serde(default)]
    pub liquidity_initial: StringEncodedDecimal,
    #[serde(rename = "marketCap")]
    #[serde(default)]
    pub market_cap: StringEncodedDecimal,
    #[serde(rename = "marketCapInitial")]
    #[serde(default)]
    pub market_cap_initial: StringEncodedDecimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migration: Option<ScannerMigrationInfo>,
    /// Bonding curve graduation progress as a percentage (0–100). `0` means the token is already on a DEX (not a bonding curve), values between `0` and `100` indicate an active bonding curve (e.g. Pump.fun, Meteora bonding, Raydium LaunchLab, Moonshot, 4Meme), and `100` means fully graduated/migrated.
    #[serde(rename = "migrationProgress")]
    #[serde(default)]
    pub migration_progress: StringEncodedDecimal,
    pub pair: PairInfo,
    #[serde(rename = "pooledNative")]
    #[serde(default)]
    pub pooled_native: StringEncodedDecimal,
    #[serde(rename = "pooledToken")]
    #[serde(default)]
    pub pooled_token: StringEncodedDecimal,
    #[serde(default)]
    pub price: PriceInfo,
    #[serde(rename = "pumpfunCashbackBps")]
    #[serde(default)]
    pub pumpfun_cashback_bps: i64,
    #[serde(rename = "quoteSymbol")]
    #[serde(default)]
    pub quote_symbol: String,
    #[serde(rename = "socialData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_data: Option<SocialData>,
    #[serde(default)]
    pub socials: TokenSocials,
    #[serde(default)]
    pub stats: StatsInfo,
    #[serde(rename = "taxBuy")]
    #[serde(default)]
    pub tax_buy: StringEncodedDecimal,
    #[serde(rename = "taxSell")]
    #[serde(default)]
    pub tax_sell: StringEncodedDecimal,
    #[serde(default)]
    pub token: TokenInfo,
    #[serde(rename = "totalSupply")]
    #[serde(default)]
    pub total_supply: StringEncodedDecimal,
    #[serde(default)]
    pub volume24h: StringEncodedDecimal,
}

impl TokenInfoResponse {
    pub fn builder() -> TokenInfoResponseBuilder {
        <TokenInfoResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenInfoResponseBuilder {
    age_seconds: Option<i64>,
    ath: Option<StringEncodedDecimal>,
    ath_multiplier: Option<StringEncodedDecimal>,
    auto_slippage: Option<f64>,
    diff1h: Option<StringEncodedDecimal>,
    diff24h: Option<StringEncodedDecimal>,
    diff5m: Option<StringEncodedDecimal>,
    diff6h: Option<StringEncodedDecimal>,
    is_favourited: Option<bool>,
    liquidity: Option<StringEncodedDecimal>,
    liquidity_initial: Option<StringEncodedDecimal>,
    market_cap: Option<StringEncodedDecimal>,
    market_cap_initial: Option<StringEncodedDecimal>,
    migration: Option<ScannerMigrationInfo>,
    migration_progress: Option<StringEncodedDecimal>,
    pair: Option<PairInfo>,
    pooled_native: Option<StringEncodedDecimal>,
    pooled_token: Option<StringEncodedDecimal>,
    price: Option<PriceInfo>,
    pumpfun_cashback_bps: Option<i64>,
    quote_symbol: Option<String>,
    social_data: Option<SocialData>,
    socials: Option<TokenSocials>,
    stats: Option<StatsInfo>,
    tax_buy: Option<StringEncodedDecimal>,
    tax_sell: Option<StringEncodedDecimal>,
    token: Option<TokenInfo>,
    total_supply: Option<StringEncodedDecimal>,
    volume24h: Option<StringEncodedDecimal>,
}

impl TokenInfoResponseBuilder {
    pub fn age_seconds(mut self, value: i64) -> Self {
        self.age_seconds = Some(value);
        self
    }

    pub fn ath(mut self, value: StringEncodedDecimal) -> Self {
        self.ath = Some(value);
        self
    }

    pub fn ath_multiplier(mut self, value: StringEncodedDecimal) -> Self {
        self.ath_multiplier = Some(value);
        self
    }

    pub fn auto_slippage(mut self, value: f64) -> Self {
        self.auto_slippage = Some(value);
        self
    }

    pub fn diff1h(mut self, value: StringEncodedDecimal) -> Self {
        self.diff1h = Some(value);
        self
    }

    pub fn diff24h(mut self, value: StringEncodedDecimal) -> Self {
        self.diff24h = Some(value);
        self
    }

    pub fn diff5m(mut self, value: StringEncodedDecimal) -> Self {
        self.diff5m = Some(value);
        self
    }

    pub fn diff6h(mut self, value: StringEncodedDecimal) -> Self {
        self.diff6h = Some(value);
        self
    }

    pub fn is_favourited(mut self, value: bool) -> Self {
        self.is_favourited = Some(value);
        self
    }

    pub fn liquidity(mut self, value: StringEncodedDecimal) -> Self {
        self.liquidity = Some(value);
        self
    }

    pub fn liquidity_initial(mut self, value: StringEncodedDecimal) -> Self {
        self.liquidity_initial = Some(value);
        self
    }

    pub fn market_cap(mut self, value: StringEncodedDecimal) -> Self {
        self.market_cap = Some(value);
        self
    }

    pub fn market_cap_initial(mut self, value: StringEncodedDecimal) -> Self {
        self.market_cap_initial = Some(value);
        self
    }

    pub fn migration(mut self, value: ScannerMigrationInfo) -> Self {
        self.migration = Some(value);
        self
    }

    pub fn migration_progress(mut self, value: StringEncodedDecimal) -> Self {
        self.migration_progress = Some(value);
        self
    }

    pub fn pair(mut self, value: PairInfo) -> Self {
        self.pair = Some(value);
        self
    }

    pub fn pooled_native(mut self, value: StringEncodedDecimal) -> Self {
        self.pooled_native = Some(value);
        self
    }

    pub fn pooled_token(mut self, value: StringEncodedDecimal) -> Self {
        self.pooled_token = Some(value);
        self
    }

    pub fn price(mut self, value: PriceInfo) -> Self {
        self.price = Some(value);
        self
    }

    pub fn pumpfun_cashback_bps(mut self, value: i64) -> Self {
        self.pumpfun_cashback_bps = Some(value);
        self
    }

    pub fn quote_symbol(mut self, value: impl Into<String>) -> Self {
        self.quote_symbol = Some(value.into());
        self
    }

    pub fn social_data(mut self, value: SocialData) -> Self {
        self.social_data = Some(value);
        self
    }

    pub fn socials(mut self, value: TokenSocials) -> Self {
        self.socials = Some(value);
        self
    }

    pub fn stats(mut self, value: StatsInfo) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn tax_buy(mut self, value: StringEncodedDecimal) -> Self {
        self.tax_buy = Some(value);
        self
    }

    pub fn tax_sell(mut self, value: StringEncodedDecimal) -> Self {
        self.tax_sell = Some(value);
        self
    }

    pub fn token(mut self, value: TokenInfo) -> Self {
        self.token = Some(value);
        self
    }

    pub fn total_supply(mut self, value: StringEncodedDecimal) -> Self {
        self.total_supply = Some(value);
        self
    }

    pub fn volume24h(mut self, value: StringEncodedDecimal) -> Self {
        self.volume24h = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenInfoResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`age_seconds`](TokenInfoResponseBuilder::age_seconds)
    /// - [`ath`](TokenInfoResponseBuilder::ath)
    /// - [`auto_slippage`](TokenInfoResponseBuilder::auto_slippage)
    /// - [`diff1h`](TokenInfoResponseBuilder::diff1h)
    /// - [`diff24h`](TokenInfoResponseBuilder::diff24h)
    /// - [`diff5m`](TokenInfoResponseBuilder::diff5m)
    /// - [`diff6h`](TokenInfoResponseBuilder::diff6h)
    /// - [`liquidity`](TokenInfoResponseBuilder::liquidity)
    /// - [`liquidity_initial`](TokenInfoResponseBuilder::liquidity_initial)
    /// - [`market_cap`](TokenInfoResponseBuilder::market_cap)
    /// - [`market_cap_initial`](TokenInfoResponseBuilder::market_cap_initial)
    /// - [`migration_progress`](TokenInfoResponseBuilder::migration_progress)
    /// - [`pair`](TokenInfoResponseBuilder::pair)
    /// - [`pooled_native`](TokenInfoResponseBuilder::pooled_native)
    /// - [`pooled_token`](TokenInfoResponseBuilder::pooled_token)
    /// - [`price`](TokenInfoResponseBuilder::price)
    /// - [`pumpfun_cashback_bps`](TokenInfoResponseBuilder::pumpfun_cashback_bps)
    /// - [`quote_symbol`](TokenInfoResponseBuilder::quote_symbol)
    /// - [`socials`](TokenInfoResponseBuilder::socials)
    /// - [`stats`](TokenInfoResponseBuilder::stats)
    /// - [`tax_buy`](TokenInfoResponseBuilder::tax_buy)
    /// - [`tax_sell`](TokenInfoResponseBuilder::tax_sell)
    /// - [`token`](TokenInfoResponseBuilder::token)
    /// - [`total_supply`](TokenInfoResponseBuilder::total_supply)
    /// - [`volume24h`](TokenInfoResponseBuilder::volume24h)
    pub fn build(self) -> Result<TokenInfoResponse, BuildError> {
        Ok(TokenInfoResponse {
            age_seconds: self
                .age_seconds
                .ok_or_else(|| BuildError::missing_field("age_seconds"))?,
            ath: self.ath.ok_or_else(|| BuildError::missing_field("ath"))?,
            ath_multiplier: self.ath_multiplier,
            auto_slippage: self
                .auto_slippage
                .ok_or_else(|| BuildError::missing_field("auto_slippage"))?,
            diff1h: self
                .diff1h
                .ok_or_else(|| BuildError::missing_field("diff1h"))?,
            diff24h: self
                .diff24h
                .ok_or_else(|| BuildError::missing_field("diff24h"))?,
            diff5m: self
                .diff5m
                .ok_or_else(|| BuildError::missing_field("diff5m"))?,
            diff6h: self
                .diff6h
                .ok_or_else(|| BuildError::missing_field("diff6h"))?,
            is_favourited: self.is_favourited,
            liquidity: self
                .liquidity
                .ok_or_else(|| BuildError::missing_field("liquidity"))?,
            liquidity_initial: self
                .liquidity_initial
                .ok_or_else(|| BuildError::missing_field("liquidity_initial"))?,
            market_cap: self
                .market_cap
                .ok_or_else(|| BuildError::missing_field("market_cap"))?,
            market_cap_initial: self
                .market_cap_initial
                .ok_or_else(|| BuildError::missing_field("market_cap_initial"))?,
            migration: self.migration,
            migration_progress: self
                .migration_progress
                .ok_or_else(|| BuildError::missing_field("migration_progress"))?,
            pair: self.pair.ok_or_else(|| BuildError::missing_field("pair"))?,
            pooled_native: self
                .pooled_native
                .ok_or_else(|| BuildError::missing_field("pooled_native"))?,
            pooled_token: self
                .pooled_token
                .ok_or_else(|| BuildError::missing_field("pooled_token"))?,
            price: self
                .price
                .ok_or_else(|| BuildError::missing_field("price"))?,
            pumpfun_cashback_bps: self
                .pumpfun_cashback_bps
                .ok_or_else(|| BuildError::missing_field("pumpfun_cashback_bps"))?,
            quote_symbol: self
                .quote_symbol
                .ok_or_else(|| BuildError::missing_field("quote_symbol"))?,
            social_data: self.social_data,
            socials: self
                .socials
                .ok_or_else(|| BuildError::missing_field("socials"))?,
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
            tax_buy: self
                .tax_buy
                .ok_or_else(|| BuildError::missing_field("tax_buy"))?,
            tax_sell: self
                .tax_sell
                .ok_or_else(|| BuildError::missing_field("tax_sell"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
            total_supply: self
                .total_supply
                .ok_or_else(|| BuildError::missing_field("total_supply"))?,
            volume24h: self
                .volume24h
                .ok_or_else(|| BuildError::missing_field("volume24h"))?,
        })
    }
}
