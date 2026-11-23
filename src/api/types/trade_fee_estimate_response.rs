pub use crate::prelude::*;

/// Estimated trade priority fee in the chain’s native unit and its USD equivalent.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeFeeEstimateResponse {
    /// Estimated priority fee for one swap, in native currency. Chains other than Solana report 0.
    #[serde(rename = "gasFeeNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub gas_fee_native: f64,
    /// Exact decimal string for `gasFeeNative`.
    #[serde(rename = "gasFeeNativeStr")]
    pub gas_fee_native_str: String,
    /// Estimated priority fee for one swap, in USD. Chains other than Solana report 0.
    #[serde(rename = "gasFeeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub gas_fee_usd: f64,
    /// Exact decimal string for `gasFeeUsd`.
    #[serde(rename = "gasFeeUsdStr")]
    pub gas_fee_usd_str: String,
}

impl TradeFeeEstimateResponse {
    pub fn builder() -> TradeFeeEstimateResponseBuilder {
        <TradeFeeEstimateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeFeeEstimateResponseBuilder {
    gas_fee_native: Option<f64>,
    gas_fee_native_str: Option<String>,
    gas_fee_usd: Option<f64>,
    gas_fee_usd_str: Option<String>,
}

impl TradeFeeEstimateResponseBuilder {
    pub fn gas_fee_native(mut self, value: f64) -> Self {
        self.gas_fee_native = Some(value);
        self
    }

    pub fn gas_fee_native_str(mut self, value: impl Into<String>) -> Self {
        self.gas_fee_native_str = Some(value.into());
        self
    }

    pub fn gas_fee_usd(mut self, value: f64) -> Self {
        self.gas_fee_usd = Some(value);
        self
    }

    pub fn gas_fee_usd_str(mut self, value: impl Into<String>) -> Self {
        self.gas_fee_usd_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TradeFeeEstimateResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`gas_fee_native`](TradeFeeEstimateResponseBuilder::gas_fee_native)
    /// - [`gas_fee_native_str`](TradeFeeEstimateResponseBuilder::gas_fee_native_str)
    /// - [`gas_fee_usd`](TradeFeeEstimateResponseBuilder::gas_fee_usd)
    /// - [`gas_fee_usd_str`](TradeFeeEstimateResponseBuilder::gas_fee_usd_str)
    pub fn build(self) -> Result<TradeFeeEstimateResponse, BuildError> {
        Ok(TradeFeeEstimateResponse {
            gas_fee_native: self
                .gas_fee_native
                .ok_or_else(|| BuildError::missing_field("gas_fee_native"))?,
            gas_fee_native_str: self
                .gas_fee_native_str
                .ok_or_else(|| BuildError::missing_field("gas_fee_native_str"))?,
            gas_fee_usd: self
                .gas_fee_usd
                .ok_or_else(|| BuildError::missing_field("gas_fee_usd"))?,
            gas_fee_usd_str: self
                .gas_fee_usd_str
                .ok_or_else(|| BuildError::missing_field("gas_fee_usd_str"))?,
        })
    }
}
