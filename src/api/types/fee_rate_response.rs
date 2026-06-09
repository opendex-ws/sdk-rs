pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FeeRateResponse {
    /// Affiliate commission rate as a percentage: `1.0` = 1%.
    #[serde(rename = "affiliateRate")]
    #[serde(default)]
    pub affiliate_rate: StringEncodedDecimal,
    #[serde(rename = "cashbackAvailable")]
    #[serde(default)]
    pub cashback_available: StringEncodedDecimal,
    /// Cashback rate as a percentage: `1.0` = 1%. Scales with trading volume.
    #[serde(rename = "cashbackRate")]
    #[serde(default)]
    pub cashback_rate: StringEncodedDecimal,
    /// System fee rate as a percentage: `1.0` = 1%.
    #[serde(rename = "systemFeeRate")]
    #[serde(default)]
    pub system_fee_rate: StringEncodedDecimal,
}

impl FeeRateResponse {
    pub fn builder() -> FeeRateResponseBuilder {
        <FeeRateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FeeRateResponseBuilder {
    affiliate_rate: Option<StringEncodedDecimal>,
    cashback_available: Option<StringEncodedDecimal>,
    cashback_rate: Option<StringEncodedDecimal>,
    system_fee_rate: Option<StringEncodedDecimal>,
}

impl FeeRateResponseBuilder {
    pub fn affiliate_rate(mut self, value: StringEncodedDecimal) -> Self {
        self.affiliate_rate = Some(value);
        self
    }

    pub fn cashback_available(mut self, value: StringEncodedDecimal) -> Self {
        self.cashback_available = Some(value);
        self
    }

    pub fn cashback_rate(mut self, value: StringEncodedDecimal) -> Self {
        self.cashback_rate = Some(value);
        self
    }

    pub fn system_fee_rate(mut self, value: StringEncodedDecimal) -> Self {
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
