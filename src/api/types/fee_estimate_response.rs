pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FeeEstimateResponse {
    #[serde(rename = "gasFeePeg")]
    #[serde(default)]
    pub gas_fee_peg: StringEncodedDecimal,
    #[serde(rename = "gasFeeUsd")]
    #[serde(default)]
    pub gas_fee_usd: StringEncodedDecimal,
}

impl FeeEstimateResponse {
    pub fn builder() -> FeeEstimateResponseBuilder {
        <FeeEstimateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FeeEstimateResponseBuilder {
    gas_fee_peg: Option<StringEncodedDecimal>,
    gas_fee_usd: Option<StringEncodedDecimal>,
}

impl FeeEstimateResponseBuilder {
    pub fn gas_fee_peg(mut self, value: StringEncodedDecimal) -> Self {
        self.gas_fee_peg = Some(value);
        self
    }

    pub fn gas_fee_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.gas_fee_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FeeEstimateResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`gas_fee_peg`](FeeEstimateResponseBuilder::gas_fee_peg)
    /// - [`gas_fee_usd`](FeeEstimateResponseBuilder::gas_fee_usd)
    pub fn build(self) -> Result<FeeEstimateResponse, BuildError> {
        Ok(FeeEstimateResponse {
            gas_fee_peg: self
                .gas_fee_peg
                .ok_or_else(|| BuildError::missing_field("gas_fee_peg"))?,
            gas_fee_usd: self
                .gas_fee_usd
                .ok_or_else(|| BuildError::missing_field("gas_fee_usd"))?,
        })
    }
}
