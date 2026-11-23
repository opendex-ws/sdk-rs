pub use crate::prelude::*;

/// Parameters identifying a pending cancellation request: the targeted swap.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AbortExecutionDetail {
    /// Echo of the accepted cancellation request. It does not confirm that cancellation finished.
    pub request: AbortExecutionDetailRequest,
}

impl AbortExecutionDetail {
    pub fn builder() -> AbortExecutionDetailBuilder {
        <AbortExecutionDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AbortExecutionDetailBuilder {
    request: Option<AbortExecutionDetailRequest>,
}

impl AbortExecutionDetailBuilder {
    pub fn request(mut self, value: AbortExecutionDetailRequest) -> Self {
        self.request = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AbortExecutionDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`request`](AbortExecutionDetailBuilder::request)
    pub fn build(self) -> Result<AbortExecutionDetail, BuildError> {
        Ok(AbortExecutionDetail {
            request: self
                .request
                .ok_or_else(|| BuildError::missing_field("request"))?,
        })
    }
}
