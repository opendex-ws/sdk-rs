pub use crate::prelude::*;

/// Current referral fee-rate snapshot for one chain, including system, affiliate, and cashback rates as percentages and the available cashback amount in that chain’s peg-token units.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReferralChainFeeRate {
    #[serde(flatten)]
    pub fee_rate_response_fields: FeeRateResponse,
    /// Chain these fee rates apply to.
    pub chain: ReferralChainFeeRateChain,
}

impl ReferralChainFeeRate {
    pub fn builder() -> ReferralChainFeeRateBuilder {
        <ReferralChainFeeRateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReferralChainFeeRateBuilder {
    fee_rate_response_fields: Option<FeeRateResponse>,
    chain: Option<ReferralChainFeeRateChain>,
}

impl ReferralChainFeeRateBuilder {
    pub fn fee_rate_response_fields(mut self, value: FeeRateResponse) -> Self {
        self.fee_rate_response_fields = Some(value);
        self
    }

    pub fn chain(mut self, value: ReferralChainFeeRateChain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReferralChainFeeRate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fee_rate_response_fields`](ReferralChainFeeRateBuilder::fee_rate_response_fields)
    /// - [`chain`](ReferralChainFeeRateBuilder::chain)
    pub fn build(self) -> Result<ReferralChainFeeRate, BuildError> {
        Ok(ReferralChainFeeRate {
            fee_rate_response_fields: self
                .fee_rate_response_fields
                .ok_or_else(|| BuildError::missing_field("fee_rate_response_fields"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
        })
    }
}
