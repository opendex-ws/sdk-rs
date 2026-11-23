pub use crate::prelude::*;

/// Telegram forum topic the message was posted in, not the topic filter that matched it. Omitted unless both its ID and name are known.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgCallContextTopic {
    /// Numeric identifier of the Telegram forum topic containing the message.
    #[serde(rename = "topicId")]
    pub topic_id: i64,
    /// Name of the Telegram forum topic containing the message.
    #[serde(rename = "topicName")]
    pub topic_name: String,
}

impl TgCallContextTopic {
    pub fn builder() -> TgCallContextTopicBuilder {
        <TgCallContextTopicBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgCallContextTopicBuilder {
    topic_id: Option<i64>,
    topic_name: Option<String>,
}

impl TgCallContextTopicBuilder {
    pub fn topic_id(mut self, value: i64) -> Self {
        self.topic_id = Some(value);
        self
    }

    pub fn topic_name(mut self, value: impl Into<String>) -> Self {
        self.topic_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TgCallContextTopic`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic_id`](TgCallContextTopicBuilder::topic_id)
    /// - [`topic_name`](TgCallContextTopicBuilder::topic_name)
    pub fn build(self) -> Result<TgCallContextTopic, BuildError> {
        Ok(TgCallContextTopic {
            topic_id: self
                .topic_id
                .ok_or_else(|| BuildError::missing_field("topic_id"))?,
            topic_name: self
                .topic_name
                .ok_or_else(|| BuildError::missing_field("topic_name"))?,
        })
    }
}
