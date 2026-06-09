pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TelegramChatResponse {
    #[serde(rename = "chatId")]
    #[serde(default)]
    pub chat_id: i64,
    #[serde(rename = "chatName")]
    #[serde(default)]
    pub chat_name: String,
    #[serde(rename = "chatType")]
    pub chat_type: ChatType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<TelegramChatFilter>,
    #[serde(rename = "isEnabled")]
    #[serde(default)]
    pub is_enabled: bool,
    #[serde(rename = "isSuperGroup")]
    #[serde(default)]
    pub is_super_group: bool,
    #[serde(rename = "pendingTask")]
    #[serde(default)]
    pub pending_task: bool,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl TelegramChatResponse {
    pub fn builder() -> TelegramChatResponseBuilder {
        <TelegramChatResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TelegramChatResponseBuilder {
    chat_id: Option<i64>,
    chat_name: Option<String>,
    chat_type: Option<ChatType>,
    filter: Option<TelegramChatFilter>,
    is_enabled: Option<bool>,
    is_super_group: Option<bool>,
    pending_task: Option<bool>,
    photo_id: Option<String>,
}

impl TelegramChatResponseBuilder {
    pub fn chat_id(mut self, value: i64) -> Self {
        self.chat_id = Some(value);
        self
    }

    pub fn chat_name(mut self, value: impl Into<String>) -> Self {
        self.chat_name = Some(value.into());
        self
    }

    pub fn chat_type(mut self, value: ChatType) -> Self {
        self.chat_type = Some(value);
        self
    }

    pub fn filter(mut self, value: TelegramChatFilter) -> Self {
        self.filter = Some(value);
        self
    }

    pub fn is_enabled(mut self, value: bool) -> Self {
        self.is_enabled = Some(value);
        self
    }

    pub fn is_super_group(mut self, value: bool) -> Self {
        self.is_super_group = Some(value);
        self
    }

    pub fn pending_task(mut self, value: bool) -> Self {
        self.pending_task = Some(value);
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TelegramChatResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chat_id`](TelegramChatResponseBuilder::chat_id)
    /// - [`chat_name`](TelegramChatResponseBuilder::chat_name)
    /// - [`chat_type`](TelegramChatResponseBuilder::chat_type)
    /// - [`is_enabled`](TelegramChatResponseBuilder::is_enabled)
    /// - [`is_super_group`](TelegramChatResponseBuilder::is_super_group)
    /// - [`pending_task`](TelegramChatResponseBuilder::pending_task)
    pub fn build(self) -> Result<TelegramChatResponse, BuildError> {
        Ok(TelegramChatResponse {
            chat_id: self
                .chat_id
                .ok_or_else(|| BuildError::missing_field("chat_id"))?,
            chat_name: self
                .chat_name
                .ok_or_else(|| BuildError::missing_field("chat_name"))?,
            chat_type: self
                .chat_type
                .ok_or_else(|| BuildError::missing_field("chat_type"))?,
            filter: self.filter,
            is_enabled: self
                .is_enabled
                .ok_or_else(|| BuildError::missing_field("is_enabled"))?,
            is_super_group: self
                .is_super_group
                .ok_or_else(|| BuildError::missing_field("is_super_group"))?,
            pending_task: self
                .pending_task
                .ok_or_else(|| BuildError::missing_field("pending_task"))?,
            photo_id: self.photo_id,
        })
    }
}
