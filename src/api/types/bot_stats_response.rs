pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotStatsResponse {
    #[serde(default)]
    pub data: Vec<BotStatsItem>,
}

impl BotStatsResponse {
    pub fn builder() -> BotStatsResponseBuilder {
        <BotStatsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotStatsResponseBuilder {
    data: Option<Vec<BotStatsItem>>,
}

impl BotStatsResponseBuilder {
    pub fn data(mut self, value: Vec<BotStatsItem>) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotStatsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](BotStatsResponseBuilder::data)
    pub fn build(self) -> Result<BotStatsResponse, BuildError> {
        Ok(BotStatsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
