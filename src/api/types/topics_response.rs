pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TopicsResponse {
    #[serde(default)]
    pub data: Vec<TopicEntry>,
}

impl TopicsResponse {
    pub fn builder() -> TopicsResponseBuilder {
        <TopicsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TopicsResponseBuilder {
    data: Option<Vec<TopicEntry>>,
}

impl TopicsResponseBuilder {
    pub fn data(mut self, value: Vec<TopicEntry>) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TopicsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](TopicsResponseBuilder::data)
    pub fn build(self) -> Result<TopicsResponse, BuildError> {
        Ok(TopicsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
