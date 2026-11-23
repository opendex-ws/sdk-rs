pub use crate::prelude::*;

/// Per-chain summary of the authenticated user's affiliate commission revenue.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChainCommissionSummary {
    /// Affiliate commission earned on this chain across all time, in USD.
    #[serde(rename = "affiliateRevenueUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub affiliate_revenue_usd: f64,
    /// Chain this summary covers.
    pub chain: ChainCommissionSummaryChain,
}

impl ChainCommissionSummary {
    pub fn builder() -> ChainCommissionSummaryBuilder {
        <ChainCommissionSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChainCommissionSummaryBuilder {
    affiliate_revenue_usd: Option<f64>,
    chain: Option<ChainCommissionSummaryChain>,
}

impl ChainCommissionSummaryBuilder {
    pub fn affiliate_revenue_usd(mut self, value: f64) -> Self {
        self.affiliate_revenue_usd = Some(value);
        self
    }

    pub fn chain(mut self, value: ChainCommissionSummaryChain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChainCommissionSummary`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affiliate_revenue_usd`](ChainCommissionSummaryBuilder::affiliate_revenue_usd)
    /// - [`chain`](ChainCommissionSummaryBuilder::chain)
    pub fn build(self) -> Result<ChainCommissionSummary, BuildError> {
        Ok(ChainCommissionSummary {
            affiliate_revenue_usd: self
                .affiliate_revenue_usd
                .ok_or_else(|| BuildError::missing_field("affiliate_revenue_usd"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
        })
    }
}
