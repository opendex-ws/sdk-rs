pub use crate::prelude::*;

/// Details of the sell request associated with this execution. The required `request` includes a non-negative `pct` value expressed in percentage units.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SellExecutionDetail {
    /// The sell request this execution came from.
    pub request: SellTradeRequest,
}

impl SellExecutionDetail {
    pub fn builder() -> SellExecutionDetailBuilder {
        <SellExecutionDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SellExecutionDetailBuilder {
    request: Option<SellTradeRequest>,
}

impl SellExecutionDetailBuilder {
    pub fn request(mut self, value: SellTradeRequest) -> Self {
        self.request = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SellExecutionDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`request`](SellExecutionDetailBuilder::request)
    pub fn build(self) -> Result<SellExecutionDetail, BuildError> {
        Ok(SellExecutionDetail {
            request: self
                .request
                .ok_or_else(|| BuildError::missing_field("request"))?,
        })
    }
}
