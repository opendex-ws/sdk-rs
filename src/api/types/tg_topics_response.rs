pub use crate::prelude::*;

/// Complete list of forum topics available for a chat, returned as one non-paginated collection.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgTopicsResponse {
    /// Forum topics in the chat. Not paginated.
    pub topics: Vec<TgTopicEntry>,
}

impl TgTopicsResponse {
    pub fn builder() -> TgTopicsResponseBuilder {
        <TgTopicsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgTopicsResponseBuilder {
    topics: Option<Vec<TgTopicEntry>>,
}

impl TgTopicsResponseBuilder {
    pub fn topics(mut self, value: Vec<TgTopicEntry>) -> Self {
        self.topics = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TgTopicsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topics`](TgTopicsResponseBuilder::topics)
    pub fn build(self) -> Result<TgTopicsResponse, BuildError> {
        Ok(TgTopicsResponse {
            topics: self
                .topics
                .ok_or_else(|| BuildError::missing_field("topics"))?,
        })
    }
}
