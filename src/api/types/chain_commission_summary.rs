pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ChainCommissionSummary {
    #[serde(rename = "affiliateRevenueUsd")]
    #[serde(default)]
    pub affiliate_revenue_usd: StringEncodedDecimal,
    #[serde(rename = "boostRevenueUsd")]
    #[serde(default)]
    pub boost_revenue_usd: StringEncodedDecimal,
    pub chain: SupportedChainName,
    #[serde(rename = "poolRevenueUsd")]
    #[serde(default)]
    pub pool_revenue_usd: StringEncodedDecimal,
}

impl ChainCommissionSummary {
    pub fn builder() -> ChainCommissionSummaryBuilder {
        <ChainCommissionSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChainCommissionSummaryBuilder {
    affiliate_revenue_usd: Option<StringEncodedDecimal>,
    boost_revenue_usd: Option<StringEncodedDecimal>,
    chain: Option<SupportedChainName>,
    pool_revenue_usd: Option<StringEncodedDecimal>,
}

impl ChainCommissionSummaryBuilder {
    pub fn affiliate_revenue_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.affiliate_revenue_usd = Some(value);
        self
    }

    pub fn boost_revenue_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.boost_revenue_usd = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn pool_revenue_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.pool_revenue_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChainCommissionSummary`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affiliate_revenue_usd`](ChainCommissionSummaryBuilder::affiliate_revenue_usd)
    /// - [`boost_revenue_usd`](ChainCommissionSummaryBuilder::boost_revenue_usd)
    /// - [`chain`](ChainCommissionSummaryBuilder::chain)
    /// - [`pool_revenue_usd`](ChainCommissionSummaryBuilder::pool_revenue_usd)
    pub fn build(self) -> Result<ChainCommissionSummary, BuildError> {
        Ok(ChainCommissionSummary {
            affiliate_revenue_usd: self
                .affiliate_revenue_usd
                .ok_or_else(|| BuildError::missing_field("affiliate_revenue_usd"))?,
            boost_revenue_usd: self
                .boost_revenue_usd
                .ok_or_else(|| BuildError::missing_field("boost_revenue_usd"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            pool_revenue_usd: self
                .pool_revenue_usd
                .ok_or_else(|| BuildError::missing_field("pool_revenue_usd"))?,
        })
    }
}
