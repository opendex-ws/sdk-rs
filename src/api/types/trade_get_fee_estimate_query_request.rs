pub use crate::prelude::*;

/// Query parameters for trade_get_fee_estimate
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeGetFeeEstimateQueryRequest {
    pub r#type: GasPriceType,
}

impl TradeGetFeeEstimateQueryRequest {
    pub fn builder() -> TradeGetFeeEstimateQueryRequestBuilder {
        <TradeGetFeeEstimateQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeGetFeeEstimateQueryRequestBuilder {
    r#type: Option<GasPriceType>,
}

impl TradeGetFeeEstimateQueryRequestBuilder {
    pub fn r#type(mut self, value: GasPriceType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeGetFeeEstimateQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](TradeGetFeeEstimateQueryRequestBuilder::r#type)
    pub fn build(self) -> Result<TradeGetFeeEstimateQueryRequest, BuildError> {
        Ok(TradeGetFeeEstimateQueryRequest {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
