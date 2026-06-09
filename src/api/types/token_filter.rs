pub use crate::prelude::*;

/// All filters applied to tokens in a user list. All specified filters are AND'd together — a token must match every filter to be included.
/// Omit any field to skip that filter entirely.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenFilter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<ActivityFilter>,
    #[serde(rename = "ageHours")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub age_hours: Option<RangeFilterF32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<SupportedChainName>,
    /// Only include tokens that have paid for DEX promotion/listing.
    #[serde(rename = "dexPaid")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dex_paid: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holders: Option<HolderFilter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liquidity: Option<RangeFilterF32>,
    #[serde(rename = "marketCap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_cap: Option<RangeFilterF32>,
    /// Filter by launch platform. Accepts both DEX routers (e.g. RAYDIUM, PUMPFUN) and
    /// sub-platforms (e.g. BELIEVE, LETS_BONK, BAGS). When both are present they are OR'd.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platforms: Option<Vec<DexFilter>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security: Option<SecurityFilter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub socials: Option<SocialsFilter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<SourcesFilter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax: Option<TaxFilter>,
}

impl TokenFilter {
    pub fn builder() -> TokenFilterBuilder {
        <TokenFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenFilterBuilder {
    activity: Option<ActivityFilter>,
    age_hours: Option<RangeFilterF32>,
    chain: Option<SupportedChainName>,
    dex_paid: Option<bool>,
    holders: Option<HolderFilter>,
    liquidity: Option<RangeFilterF32>,
    market_cap: Option<RangeFilterF32>,
    platforms: Option<Vec<DexFilter>>,
    security: Option<SecurityFilter>,
    socials: Option<SocialsFilter>,
    sources: Option<SourcesFilter>,
    tax: Option<TaxFilter>,
}

impl TokenFilterBuilder {
    pub fn activity(mut self, value: ActivityFilter) -> Self {
        self.activity = Some(value);
        self
    }

    pub fn age_hours(mut self, value: RangeFilterF32) -> Self {
        self.age_hours = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn dex_paid(mut self, value: bool) -> Self {
        self.dex_paid = Some(value);
        self
    }

    pub fn holders(mut self, value: HolderFilter) -> Self {
        self.holders = Some(value);
        self
    }

    pub fn liquidity(mut self, value: RangeFilterF32) -> Self {
        self.liquidity = Some(value);
        self
    }

    pub fn market_cap(mut self, value: RangeFilterF32) -> Self {
        self.market_cap = Some(value);
        self
    }

    pub fn platforms(mut self, value: Vec<DexFilter>) -> Self {
        self.platforms = Some(value);
        self
    }

    pub fn security(mut self, value: SecurityFilter) -> Self {
        self.security = Some(value);
        self
    }

    pub fn socials(mut self, value: SocialsFilter) -> Self {
        self.socials = Some(value);
        self
    }

    pub fn sources(mut self, value: SourcesFilter) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn tax(mut self, value: TaxFilter) -> Self {
        self.tax = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenFilter`].
    pub fn build(self) -> Result<TokenFilter, BuildError> {
        Ok(TokenFilter {
            activity: self.activity,
            age_hours: self.age_hours,
            chain: self.chain,
            dex_paid: self.dex_paid,
            holders: self.holders,
            liquidity: self.liquidity,
            market_cap: self.market_cap,
            platforms: self.platforms,
            security: self.security,
            socials: self.socials,
            sources: self.sources,
            tax: self.tax,
        })
    }
}
