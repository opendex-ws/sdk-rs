pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SellHistoryResponse {
    #[serde(default)]
    pub manual: Vec<SellHistoryItem>,
    #[serde(rename = "stopLoss")]
    #[serde(default)]
    pub stop_loss: Vec<SellHistoryItem>,
    #[serde(default)]
    pub target: Vec<SellHistoryItem>,
}

impl SellHistoryResponse {
    pub fn builder() -> SellHistoryResponseBuilder {
        <SellHistoryResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SellHistoryResponseBuilder {
    manual: Option<Vec<SellHistoryItem>>,
    stop_loss: Option<Vec<SellHistoryItem>>,
    target: Option<Vec<SellHistoryItem>>,
}

impl SellHistoryResponseBuilder {
    pub fn manual(mut self, value: Vec<SellHistoryItem>) -> Self {
        self.manual = Some(value);
        self
    }

    pub fn stop_loss(mut self, value: Vec<SellHistoryItem>) -> Self {
        self.stop_loss = Some(value);
        self
    }

    pub fn target(mut self, value: Vec<SellHistoryItem>) -> Self {
        self.target = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SellHistoryResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`manual`](SellHistoryResponseBuilder::manual)
    /// - [`stop_loss`](SellHistoryResponseBuilder::stop_loss)
    /// - [`target`](SellHistoryResponseBuilder::target)
    pub fn build(self) -> Result<SellHistoryResponse, BuildError> {
        Ok(SellHistoryResponse {
            manual: self
                .manual
                .ok_or_else(|| BuildError::missing_field("manual"))?,
            stop_loss: self
                .stop_loss
                .ok_or_else(|| BuildError::missing_field("stop_loss"))?,
            target: self
                .target
                .ok_or_else(|| BuildError::missing_field("target"))?,
        })
    }
}
