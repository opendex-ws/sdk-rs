pub use crate::prelude::*;

/// Details echoed in an abort-all response. The `request` member echoes the accepted cancel body, including the targeted `tradeId`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AbortAllExecutionDetail {
    /// Echo of the accepted cancel body, identifying the targeted trade.
    pub request: AbortAllExecutionDetailRequest,
}

impl AbortAllExecutionDetail {
    pub fn builder() -> AbortAllExecutionDetailBuilder {
        <AbortAllExecutionDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AbortAllExecutionDetailBuilder {
    request: Option<AbortAllExecutionDetailRequest>,
}

impl AbortAllExecutionDetailBuilder {
    pub fn request(mut self, value: AbortAllExecutionDetailRequest) -> Self {
        self.request = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AbortAllExecutionDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`request`](AbortAllExecutionDetailBuilder::request)
    pub fn build(self) -> Result<AbortAllExecutionDetail, BuildError> {
        Ok(AbortAllExecutionDetail {
            request: self
                .request
                .ok_or_else(|| BuildError::missing_field("request"))?,
        })
    }
}
