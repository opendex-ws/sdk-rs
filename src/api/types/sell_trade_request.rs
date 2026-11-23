pub use crate::prelude::*;

/// Parameters for selling a percentage of the applicable trade balance or wallet token holdings. Send `pct` in percentage points: `50` means 50%, and `100` means the full applicable balance.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SellTradeRequest {
    /// Share of the trade's token balance to sell. `100` sells everything, and there is no upper limit.
    #[serde(with = "crate::core::number_serializers")]
    pub pct: f64,
}

impl SellTradeRequest {
    pub fn builder() -> SellTradeRequestBuilder {
        <SellTradeRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SellTradeRequestBuilder {
    pct: Option<f64>,
}

impl SellTradeRequestBuilder {
    pub fn pct(mut self, value: f64) -> Self {
        self.pct = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SellTradeRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pct`](SellTradeRequestBuilder::pct)
    pub fn build(self) -> Result<SellTradeRequest, BuildError> {
        Ok(SellTradeRequest {
            pct: self.pct.ok_or_else(|| BuildError::missing_field("pct"))?,
        })
    }
}
