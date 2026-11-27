pub use crate::prelude::*;

/// Optional body of POST /v2/referral/withdrawals.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AffiliateWithdrawalRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<AffiliateClaimChain>,
}

impl AffiliateWithdrawalRequest {
    pub fn builder() -> AffiliateWithdrawalRequestBuilder {
        <AffiliateWithdrawalRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AffiliateWithdrawalRequestBuilder {
    chain: Option<AffiliateClaimChain>,
}

impl AffiliateWithdrawalRequestBuilder {
    pub fn chain(mut self, value: AffiliateClaimChain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AffiliateWithdrawalRequest`].
    pub fn build(self) -> Result<AffiliateWithdrawalRequest, BuildError> {
        Ok(AffiliateWithdrawalRequest {
            chain: self.chain,
        })
    }
}
