pub use crate::prelude::*;

/// A Telegram forum topic available in a chat, pairing its identifier with its display name.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgTopicEntry {
    /// Identifier of the Telegram forum topic within its chat.
    #[serde(rename = "topicId")]
    pub topic_id: i64,
    /// Display name of the Telegram forum topic.
    #[serde(rename = "topicName")]
    pub topic_name: String,
}

impl TgTopicEntry {
    pub fn builder() -> TgTopicEntryBuilder {
        <TgTopicEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgTopicEntryBuilder {
    topic_id: Option<i64>,
    topic_name: Option<String>,
}

impl TgTopicEntryBuilder {
    pub fn topic_id(mut self, value: i64) -> Self {
        self.topic_id = Some(value);
        self
    }

    pub fn topic_name(mut self, value: impl Into<String>) -> Self {
        self.topic_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TgTopicEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic_id`](TgTopicEntryBuilder::topic_id)
    /// - [`topic_name`](TgTopicEntryBuilder::topic_name)
    pub fn build(self) -> Result<TgTopicEntry, BuildError> {
        Ok(TgTopicEntry {
            topic_id: self
                .topic_id
                .ok_or_else(|| BuildError::missing_field("topic_id"))?,
            topic_name: self
                .topic_name
                .ok_or_else(|| BuildError::missing_field("topic_name"))?,
        })
    }
}
