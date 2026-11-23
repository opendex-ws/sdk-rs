pub use crate::prelude::*;

/// One token leg of a managed claim on an EVM chain.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AffiliateEvmClaimLeg {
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
    /// Token decimals used for display.
    pub decimals: i64,
    #[serde(rename = "explorerUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explorer_url: Option<String>,
    /// Failure code of this leg, when it failed.
    #[serde(rename = "failureCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_code: Option<String>,
    /// Token symbol.
    pub symbol: String,
    /// Token contract address copied from FeeBalance. The zero address is the native coin.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
    /// `0x` hash of the claim transaction of this leg.
    #[serde(rename = "transactionSignature")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_signature: Option<String>,
}

impl AffiliateEvmClaimLeg {
    pub fn builder() -> AffiliateEvmClaimLegBuilder {
        <AffiliateEvmClaimLegBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AffiliateEvmClaimLegBuilder {
    amount_atomic: Option<String>,
    amount_display: Option<String>,
    coupon_id: Option<String>,
    coupon_status: Option<String>,
    decimals: Option<i64>,
    explorer_url: Option<String>,
    failure_code: Option<String>,
    symbol: Option<String>,
    token_address: Option<String>,
    transaction_signature: Option<String>,
}

impl AffiliateEvmClaimLegBuilder {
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

    pub fn decimals(mut self, value: i64) -> Self {
        self.decimals = Some(value);
        self
    }

    pub fn explorer_url(mut self, value: impl Into<String>) -> Self {
        self.explorer_url = Some(value.into());
        self
    }

    pub fn failure_code(mut self, value: impl Into<String>) -> Self {
        self.failure_code = Some(value.into());
        self
    }

    pub fn symbol(mut self, value: impl Into<String>) -> Self {
        self.symbol = Some(value.into());
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    pub fn transaction_signature(mut self, value: impl Into<String>) -> Self {
        self.transaction_signature = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AffiliateEvmClaimLeg`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_atomic`](AffiliateEvmClaimLegBuilder::amount_atomic)
    /// - [`amount_display`](AffiliateEvmClaimLegBuilder::amount_display)
    /// - [`coupon_id`](AffiliateEvmClaimLegBuilder::coupon_id)
    /// - [`coupon_status`](AffiliateEvmClaimLegBuilder::coupon_status)
    /// - [`decimals`](AffiliateEvmClaimLegBuilder::decimals)
    /// - [`symbol`](AffiliateEvmClaimLegBuilder::symbol)
    /// - [`token_address`](AffiliateEvmClaimLegBuilder::token_address)
    pub fn build(self) -> Result<AffiliateEvmClaimLeg, BuildError> {
        Ok(AffiliateEvmClaimLeg {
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
            decimals: self
                .decimals
                .ok_or_else(|| BuildError::missing_field("decimals"))?,
            explorer_url: self.explorer_url,
            failure_code: self.failure_code,
            symbol: self
                .symbol
                .ok_or_else(|| BuildError::missing_field("symbol"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            transaction_signature: self.transaction_signature,
        })
    }
}
