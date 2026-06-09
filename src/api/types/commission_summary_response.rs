pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CommissionSummaryResponse {
    #[serde(rename = "byChain")]
    #[serde(default)]
    pub by_chain: Vec<ChainCommissionSummary>,
    #[serde(rename = "topReferrals")]
    #[serde(default)]
    pub top_referrals: Vec<ReferralRevenue>,
}

impl CommissionSummaryResponse {
    pub fn builder() -> CommissionSummaryResponseBuilder {
        <CommissionSummaryResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CommissionSummaryResponseBuilder {
    by_chain: Option<Vec<ChainCommissionSummary>>,
    top_referrals: Option<Vec<ReferralRevenue>>,
}

impl CommissionSummaryResponseBuilder {
    pub fn by_chain(mut self, value: Vec<ChainCommissionSummary>) -> Self {
        self.by_chain = Some(value);
        self
    }

    pub fn top_referrals(mut self, value: Vec<ReferralRevenue>) -> Self {
        self.top_referrals = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CommissionSummaryResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`by_chain`](CommissionSummaryResponseBuilder::by_chain)
    /// - [`top_referrals`](CommissionSummaryResponseBuilder::top_referrals)
    pub fn build(self) -> Result<CommissionSummaryResponse, BuildError> {
        Ok(CommissionSummaryResponse {
            by_chain: self
                .by_chain
                .ok_or_else(|| BuildError::missing_field("by_chain"))?,
            top_referrals: self
                .top_referrals
                .ok_or_else(|| BuildError::missing_field("top_referrals"))?,
        })
    }
}
