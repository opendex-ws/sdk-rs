pub use crate::prelude::*;

/// Fee rate information for a specific chain, including the chain identifier.
/// Wraps `FeeRateResponse` with a `chain` discriminator so fee rates for all
/// supported chains can be returned in a single array.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ChainFeeRateResponse {
    #[serde(flatten)]
    pub fee_rate_response_fields: FeeRateResponse,
    /// The blockchain network this fee rate applies to.
    pub chain: SupportedChainName,
}

impl ChainFeeRateResponse {
    pub fn builder() -> ChainFeeRateResponseBuilder {
        <ChainFeeRateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChainFeeRateResponseBuilder {
    fee_rate_response_fields: Option<FeeRateResponse>,
    chain: Option<SupportedChainName>,
}

impl ChainFeeRateResponseBuilder {
    pub fn fee_rate_response_fields(mut self, value: FeeRateResponse) -> Self {
        self.fee_rate_response_fields = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChainFeeRateResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fee_rate_response_fields`](ChainFeeRateResponseBuilder::fee_rate_response_fields)
    /// - [`chain`](ChainFeeRateResponseBuilder::chain)
    pub fn build(self) -> Result<ChainFeeRateResponse, BuildError> {
        Ok(ChainFeeRateResponse {
            fee_rate_response_fields: self
                .fee_rate_response_fields
                .ok_or_else(|| BuildError::missing_field("fee_rate_response_fields"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
        })
    }
}
