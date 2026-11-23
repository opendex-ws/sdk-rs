pub use crate::prelude::*;

/// Context identifying the Telegram message sender and message, with optional forum-topic context.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgCallContext {
    /// Numeric identifier of the associated Telegram message.
    #[serde(rename = "messageId")]
    pub message_id: i64,
    /// Numeric identifier of the Telegram message sender.
    #[serde(rename = "senderId")]
    pub sender_id: i64,
    /// Display name of the Telegram message sender.
    #[serde(rename = "senderName")]
    pub sender_name: String,
    /// Telegram forum topic the message was posted in, not the topic filter that matched it. Omitted unless both its ID and name are known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<TgCallContextTopic>,
}

impl TgCallContext {
    pub fn builder() -> TgCallContextBuilder {
        <TgCallContextBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgCallContextBuilder {
    message_id: Option<i64>,
    sender_id: Option<i64>,
    sender_name: Option<String>,
    topic: Option<TgCallContextTopic>,
}

impl TgCallContextBuilder {
    pub fn message_id(mut self, value: i64) -> Self {
        self.message_id = Some(value);
        self
    }

    pub fn sender_id(mut self, value: i64) -> Self {
        self.sender_id = Some(value);
        self
    }

    pub fn sender_name(mut self, value: impl Into<String>) -> Self {
        self.sender_name = Some(value.into());
        self
    }

    pub fn topic(mut self, value: TgCallContextTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TgCallContext`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message_id`](TgCallContextBuilder::message_id)
    /// - [`sender_id`](TgCallContextBuilder::sender_id)
    /// - [`sender_name`](TgCallContextBuilder::sender_name)
    pub fn build(self) -> Result<TgCallContext, BuildError> {
        Ok(TgCallContext {
            message_id: self
                .message_id
                .ok_or_else(|| BuildError::missing_field("message_id"))?,
            sender_id: self
                .sender_id
                .ok_or_else(|| BuildError::missing_field("sender_id"))?,
            sender_name: self
                .sender_name
                .ok_or_else(|| BuildError::missing_field("sender_name"))?,
            topic: self.topic,
        })
    }
}
