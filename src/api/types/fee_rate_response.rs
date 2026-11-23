pub use crate::prelude::*;

/// Current fee rates and cashback information for the authenticated user on the requested chain.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct FeeRateResponse {
    /// Affiliate fee rate for the chain, including any boosts the user has.
    #[serde(rename = "affiliateRate")]
    #[serde(with = "crate::core::number_serializers")]
    pub affiliate_rate: f64,
    /// Cashback ready to withdraw, in the chain's peg token. Reports 0 while a withdrawal is pending.
    #[serde(rename = "cashbackAvailable")]
    #[serde(with = "crate::core::number_serializers")]
    pub cashback_available: f64,
    /// Cashback rate for the user on this chain. Rises with trading volume and caps at 25%.
    #[serde(rename = "cashbackRate")]
    #[serde(with = "crate::core::number_serializers")]
    pub cashback_rate: f64,
    /// System fee rate for the chain, after any discounts the user has. Never below 0.
    #[serde(rename = "systemFeeRate")]
    #[serde(with = "crate::core::number_serializers")]
    pub system_fee_rate: f64,
}

impl FeeRateResponse {
    pub fn builder() -> FeeRateResponseBuilder {
        <FeeRateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FeeRateResponseBuilder {
    affiliate_rate: Option<f64>,
    cashback_available: Option<f64>,
    cashback_rate: Option<f64>,
    system_fee_rate: Option<f64>,
}

impl FeeRateResponseBuilder {
    pub fn affiliate_rate(mut self, value: f64) -> Self {
        self.affiliate_rate = Some(value);
        self
    }

    pub fn cashback_available(mut self, value: f64) -> Self {
        self.cashback_available = Some(value);
        self
    }

    pub fn cashback_rate(mut self, value: f64) -> Self {
        self.cashback_rate = Some(value);
        self
    }

    pub fn system_fee_rate(mut self, value: f64) -> Self {
        self.system_fee_rate = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FeeRateResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affiliate_rate`](FeeRateResponseBuilder::affiliate_rate)
    /// - [`cashback_available`](FeeRateResponseBuilder::cashback_available)
    /// - [`cashback_rate`](FeeRateResponseBuilder::cashback_rate)
    /// - [`system_fee_rate`](FeeRateResponseBuilder::system_fee_rate)
    pub fn build(self) -> Result<FeeRateResponse, BuildError> {
        Ok(FeeRateResponse {
            affiliate_rate: self
                .affiliate_rate
                .ok_or_else(|| BuildError::missing_field("affiliate_rate"))?,
            cashback_available: self
                .cashback_available
                .ok_or_else(|| BuildError::missing_field("cashback_available"))?,
            cashback_rate: self
                .cashback_rate
                .ok_or_else(|| BuildError::missing_field("cashback_rate"))?,
            system_fee_rate: self
                .system_fee_rate
                .ok_or_else(|| BuildError::missing_field("system_fee_rate"))?,
        })
    }
}
