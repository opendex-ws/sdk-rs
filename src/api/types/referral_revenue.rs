pub use crate::prelude::*;

/// Cumulative referral revenue and commission-generating trading volume for a referred user on a supported chain, in US dollars.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReferralRevenue {
    /// Chain this revenue was earned on.
    pub chain: ReferralRevenueChain,
    /// Commission earned from this referred user across all time, in USD.
    #[serde(rename = "revenueUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub revenue_usd: f64,
    /// Username of the referred user, or their user ID when unset.
    pub username: String,
    /// Trading volume this referred user generated across all time, in USD.
    #[serde(rename = "volumeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub volume_usd: f64,
}

impl ReferralRevenue {
    pub fn builder() -> ReferralRevenueBuilder {
        <ReferralRevenueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReferralRevenueBuilder {
    chain: Option<ReferralRevenueChain>,
    revenue_usd: Option<f64>,
    username: Option<String>,
    volume_usd: Option<f64>,
}

impl ReferralRevenueBuilder {
    pub fn chain(mut self, value: ReferralRevenueChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn revenue_usd(mut self, value: f64) -> Self {
        self.revenue_usd = Some(value);
        self
    }

    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    pub fn volume_usd(mut self, value: f64) -> Self {
        self.volume_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReferralRevenue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](ReferralRevenueBuilder::chain)
    /// - [`revenue_usd`](ReferralRevenueBuilder::revenue_usd)
    /// - [`username`](ReferralRevenueBuilder::username)
    /// - [`volume_usd`](ReferralRevenueBuilder::volume_usd)
    pub fn build(self) -> Result<ReferralRevenue, BuildError> {
        Ok(ReferralRevenue {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            revenue_usd: self
                .revenue_usd
                .ok_or_else(|| BuildError::missing_field("revenue_usd"))?,
            username: self
                .username
                .ok_or_else(|| BuildError::missing_field("username"))?,
            volume_usd: self
                .volume_usd
                .ok_or_else(|| BuildError::missing_field("volume_usd"))?,
        })
    }
}
