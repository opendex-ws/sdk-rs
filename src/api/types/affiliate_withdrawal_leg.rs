pub use crate::prelude::*;

/// One reserved coupon leg on a managed withdrawal request.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AffiliateWithdrawalLeg {
    /// Smallest-unit claimed amount.
    #[serde(rename = "amountAtomic")]
    pub amount_atomic: String,
    /// Human-readable claimed amount.
    #[serde(rename = "amountDisplay")]
    pub amount_display: String,
    /// FeeCoupon id.
    #[serde(rename = "couponId")]
    pub coupon_id: String,
    /// CouponStatus text.
    #[serde(rename = "couponStatus")]
    pub coupon_status: String,
    /// Token mint copied from FeeBalance.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
}

impl AffiliateWithdrawalLeg {
    pub fn builder() -> AffiliateWithdrawalLegBuilder {
        <AffiliateWithdrawalLegBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AffiliateWithdrawalLegBuilder {
    amount_atomic: Option<String>,
    amount_display: Option<String>,
    coupon_id: Option<String>,
    coupon_status: Option<String>,
    token_address: Option<String>,
}

impl AffiliateWithdrawalLegBuilder {
    pub fn amount_atomic(mut self, value: impl Into<String>) -> Self {
        self.amount_atomic = Some(value.into());
        self
    }

    pub fn amount_display(mut self, value: impl Into<String>) -> Self {
        self.amount_display = Some(value.into());
        self
    }

    pub fn coupon_id(mut self, value: impl Into<String>) -> Self {
        self.coupon_id = Some(value.into());
        self
    }

    pub fn coupon_status(mut self, value: impl Into<String>) -> Self {
        self.coupon_status = Some(value.into());
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AffiliateWithdrawalLeg`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_atomic`](AffiliateWithdrawalLegBuilder::amount_atomic)
    /// - [`amount_display`](AffiliateWithdrawalLegBuilder::amount_display)
    /// - [`coupon_id`](AffiliateWithdrawalLegBuilder::coupon_id)
    /// - [`coupon_status`](AffiliateWithdrawalLegBuilder::coupon_status)
    /// - [`token_address`](AffiliateWithdrawalLegBuilder::token_address)
    pub fn build(self) -> Result<AffiliateWithdrawalLeg, BuildError> {
        Ok(AffiliateWithdrawalLeg {
            amount_atomic: self
                .amount_atomic
                .ok_or_else(|| BuildError::missing_field("amount_atomic"))?,
            amount_display: self
                .amount_display
                .ok_or_else(|| BuildError::missing_field("amount_display"))?,
            coupon_id: self
                .coupon_id
                .ok_or_else(|| BuildError::missing_field("coupon_id"))?,
            coupon_status: self
                .coupon_status
                .ok_or_else(|| BuildError::missing_field("coupon_status"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
        })
    }
}
