pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ReferralRevenue {
    pub chain: SupportedChainName,
    #[serde(rename = "revenueUsd")]
    #[serde(default)]
    pub revenue_usd: StringEncodedDecimal,
    #[serde(default)]
    pub username: String,
    #[serde(rename = "volumeUsd")]
    #[serde(default)]
    pub volume_usd: StringEncodedDecimal,
}

impl ReferralRevenue {
    pub fn builder() -> ReferralRevenueBuilder {
        <ReferralRevenueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReferralRevenueBuilder {
    chain: Option<SupportedChainName>,
    revenue_usd: Option<StringEncodedDecimal>,
    username: Option<String>,
    volume_usd: Option<StringEncodedDecimal>,
}

impl ReferralRevenueBuilder {
    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn revenue_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.revenue_usd = Some(value);
        self
    }

    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    pub fn volume_usd(mut self, value: StringEncodedDecimal) -> Self {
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
