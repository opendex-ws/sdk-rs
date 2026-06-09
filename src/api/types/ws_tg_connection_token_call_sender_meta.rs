pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WsTgConnectionTokenCallSenderMeta {
    #[serde(rename = "channelName")]
    #[serde(default)]
    pub channel_name: String,
    #[serde(rename = "chatId")]
    #[serde(default)]
    pub chat_id: i64,
    #[serde(rename = "messageId")]
    #[serde(default)]
    pub message_id: i64,
    #[serde(rename = "senderId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<i64>,
    #[serde(rename = "senderName")]
    #[serde(default)]
    pub sender_name: String,
}

impl WsTgConnectionTokenCallSenderMeta {
    pub fn builder() -> WsTgConnectionTokenCallSenderMetaBuilder {
        <WsTgConnectionTokenCallSenderMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTgConnectionTokenCallSenderMetaBuilder {
    channel_name: Option<String>,
    chat_id: Option<i64>,
    message_id: Option<i64>,
    sender_id: Option<i64>,
    sender_name: Option<String>,
}

impl WsTgConnectionTokenCallSenderMetaBuilder {
    pub fn channel_name(mut self, value: impl Into<String>) -> Self {
        self.channel_name = Some(value.into());
        self
    }

    pub fn chat_id(mut self, value: i64) -> Self {
        self.chat_id = Some(value);
        self
    }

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

    /// Consumes the builder and constructs a [`WsTgConnectionTokenCallSenderMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`channel_name`](WsTgConnectionTokenCallSenderMetaBuilder::channel_name)
    /// - [`chat_id`](WsTgConnectionTokenCallSenderMetaBuilder::chat_id)
    /// - [`message_id`](WsTgConnectionTokenCallSenderMetaBuilder::message_id)
    /// - [`sender_name`](WsTgConnectionTokenCallSenderMetaBuilder::sender_name)
    pub fn build(self) -> Result<WsTgConnectionTokenCallSenderMeta, BuildError> {
        Ok(WsTgConnectionTokenCallSenderMeta {
            channel_name: self
                .channel_name
                .ok_or_else(|| BuildError::missing_field("channel_name"))?,
            chat_id: self
                .chat_id
                .ok_or_else(|| BuildError::missing_field("chat_id"))?,
            message_id: self
                .message_id
                .ok_or_else(|| BuildError::missing_field("message_id"))?,
            sender_id: self.sender_id,
            sender_name: self
                .sender_name
                .ok_or_else(|| BuildError::missing_field("sender_name"))?,
        })
    }
}
