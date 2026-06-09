pub use crate::prelude::*;

/// Query parameters for referral_get_fee_rate
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ReferralGetFeeRateQueryRequest {
    pub chain: SupportedChainName,
}

impl ReferralGetFeeRateQueryRequest {
    pub fn builder() -> ReferralGetFeeRateQueryRequestBuilder {
        <ReferralGetFeeRateQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReferralGetFeeRateQueryRequestBuilder {
    chain: Option<SupportedChainName>,
}

impl ReferralGetFeeRateQueryRequestBuilder {
    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReferralGetFeeRateQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](ReferralGetFeeRateQueryRequestBuilder::chain)
    pub fn build(self) -> Result<ReferralGetFeeRateQueryRequest, BuildError> {
        Ok(ReferralGetFeeRateQueryRequest {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
        })
    }
}
