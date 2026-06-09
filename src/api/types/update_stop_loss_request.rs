pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateStopLossRequest {
    #[serde(rename = "stopLoss")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss: Option<V2StopLossType>,
}

impl UpdateStopLossRequest {
    pub fn builder() -> UpdateStopLossRequestBuilder {
        <UpdateStopLossRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateStopLossRequestBuilder {
    stop_loss: Option<V2StopLossType>,
}

impl UpdateStopLossRequestBuilder {
    pub fn stop_loss(mut self, value: V2StopLossType) -> Self {
        self.stop_loss = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateStopLossRequest`].
    pub fn build(self) -> Result<UpdateStopLossRequest, BuildError> {
        Ok(UpdateStopLossRequest {
            stop_loss: self.stop_loss,
        })
    }
}
