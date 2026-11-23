pub use crate::prelude::*;

/// Summary of referral commission activity, including revenue grouped by chain, referral fee rates, top referrals, total revenue in USD, and balances available for withdrawal.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CommissionSummaryResponse {
    /// Commission revenue for each chain.
    #[serde(rename = "byChain")]
    pub by_chain: Vec<ChainCommissionSummary>,
    /// Fee rates and available cashback for each supported chain.
    #[serde(rename = "feeRates")]
    pub fee_rates: Vec<ReferralChainFeeRate>,
    /// Up to 100 referred users, one row per chain, highest revenue first.
    #[serde(rename = "topReferrals")]
    pub top_referrals: Vec<ReferralRevenue>,
    /// Commission revenue across every chain, in USD.
    #[serde(rename = "totalRevenueUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_revenue_usd: f64,
    /// Exact decimal string for `totalRevenueUsd`.
    #[serde(rename = "totalRevenueUsdStr")]
    pub total_revenue_usd_str: String,
    /// Affiliate commission ready to withdraw, per wallet and chain. The payout token is not included, so fetch its decimals before converting.
    #[serde(rename = "withdrawableBalances")]
    pub withdrawable_balances: Vec<ReferralWithdrawableBalance>,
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
    fee_rates: Option<Vec<ReferralChainFeeRate>>,
    top_referrals: Option<Vec<ReferralRevenue>>,
    total_revenue_usd: Option<f64>,
    total_revenue_usd_str: Option<String>,
    withdrawable_balances: Option<Vec<ReferralWithdrawableBalance>>,
}

impl CommissionSummaryResponseBuilder {
    pub fn by_chain(mut self, value: Vec<ChainCommissionSummary>) -> Self {
        self.by_chain = Some(value);
        self
    }

    pub fn fee_rates(mut self, value: Vec<ReferralChainFeeRate>) -> Self {
        self.fee_rates = Some(value);
        self
    }

    pub fn top_referrals(mut self, value: Vec<ReferralRevenue>) -> Self {
        self.top_referrals = Some(value);
        self
    }

    pub fn total_revenue_usd(mut self, value: f64) -> Self {
        self.total_revenue_usd = Some(value);
        self
    }

    pub fn total_revenue_usd_str(mut self, value: impl Into<String>) -> Self {
        self.total_revenue_usd_str = Some(value.into());
        self
    }

    pub fn withdrawable_balances(mut self, value: Vec<ReferralWithdrawableBalance>) -> Self {
        self.withdrawable_balances = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CommissionSummaryResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`by_chain`](CommissionSummaryResponseBuilder::by_chain)
    /// - [`fee_rates`](CommissionSummaryResponseBuilder::fee_rates)
    /// - [`top_referrals`](CommissionSummaryResponseBuilder::top_referrals)
    /// - [`total_revenue_usd`](CommissionSummaryResponseBuilder::total_revenue_usd)
    /// - [`total_revenue_usd_str`](CommissionSummaryResponseBuilder::total_revenue_usd_str)
    /// - [`withdrawable_balances`](CommissionSummaryResponseBuilder::withdrawable_balances)
    pub fn build(self) -> Result<CommissionSummaryResponse, BuildError> {
        Ok(CommissionSummaryResponse {
            by_chain: self
                .by_chain
                .ok_or_else(|| BuildError::missing_field("by_chain"))?,
            fee_rates: self
                .fee_rates
                .ok_or_else(|| BuildError::missing_field("fee_rates"))?,
            top_referrals: self
                .top_referrals
                .ok_or_else(|| BuildError::missing_field("top_referrals"))?,
            total_revenue_usd: self
                .total_revenue_usd
                .ok_or_else(|| BuildError::missing_field("total_revenue_usd"))?,
            total_revenue_usd_str: self
                .total_revenue_usd_str
                .ok_or_else(|| BuildError::missing_field("total_revenue_usd_str"))?,
            withdrawable_balances: self
                .withdrawable_balances
                .ok_or_else(|| BuildError::missing_field("withdrawable_balances"))?,
        })
    }
}
