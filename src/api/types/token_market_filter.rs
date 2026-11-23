pub use crate::prelude::*;

/// Groups optional inclusive range filters for token age in hours, pool liquidity in USD, and fully diluted valuation in USD. Omit a range, set it to `null`, or use an empty object to apply no restriction; all supplied ranges must match.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenMarketFilter {
    /// Range for token age in hours. Age runs from the creation of the pair the token migrated from, when there is one, and from the current pair otherwise. Negative bounds count as zero.
    #[serde(rename = "ageHours")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub age_hours: Option<TokenMarketFilterAgeHours>,
    /// Range for pool liquidity in USD, counting both sides of the pool.
    #[serde(rename = "liquidityUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liquidity_usd: Option<TokenMarketFilterLiquidityUsd>,
    /// Range for fully diluted valuation in USD. A supplied `max` also excludes tokens valued at zero.
    #[serde(rename = "marketCapUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_cap_usd: Option<TokenMarketFilterMarketCapUsd>,
}

impl TokenMarketFilter {
    pub fn builder() -> TokenMarketFilterBuilder {
        <TokenMarketFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketFilterBuilder {
    age_hours: Option<TokenMarketFilterAgeHours>,
    liquidity_usd: Option<TokenMarketFilterLiquidityUsd>,
    market_cap_usd: Option<TokenMarketFilterMarketCapUsd>,
}

impl TokenMarketFilterBuilder {
    pub fn age_hours(mut self, value: TokenMarketFilterAgeHours) -> Self {
        self.age_hours = Some(value);
        self
    }

    pub fn liquidity_usd(mut self, value: TokenMarketFilterLiquidityUsd) -> Self {
        self.liquidity_usd = Some(value);
        self
    }

    pub fn market_cap_usd(mut self, value: TokenMarketFilterMarketCapUsd) -> Self {
        self.market_cap_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketFilter`].
    pub fn build(self) -> Result<TokenMarketFilter, BuildError> {
        Ok(TokenMarketFilter {
            age_hours: self.age_hours,
            liquidity_usd: self.liquidity_usd,
            market_cap_usd: self.market_cap_usd,
        })
    }
}
