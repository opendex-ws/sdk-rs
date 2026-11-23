pub use crate::prelude::*;

/// A Telegram chat the user has connected.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct VecItem {
    /// Telegram's own identifier for the chat.
    #[serde(rename = "chatId")]
    pub chat_id: i64,
    /// Name of the chat.
    #[serde(rename = "chatName")]
    pub chat_name: String,
    /// Whether the chat is a group, a channel, or a direct message.
    #[serde(rename = "chatType")]
    pub chat_type: TgChatType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<TgChatFilter>,
    /// Whether calls from this chat are being collected.
    #[serde(rename = "isEnabled")]
    pub is_enabled: bool,
    /// Whether the chat is a Telegram supergroup.
    #[serde(rename = "isSuperGroup")]
    pub is_super_group: bool,
    /// Whether a change to this chat is still being applied.
    #[serde(rename = "pendingTask")]
    pub pending_task: bool,
    /// Avatar for the chat.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl VecItem {
    pub fn builder() -> VecItemBuilder {
        <VecItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VecItemBuilder {
    chat_id: Option<i64>,
    chat_name: Option<String>,
    chat_type: Option<TgChatType>,
    filter: Option<TgChatFilter>,
    is_enabled: Option<bool>,
    is_super_group: Option<bool>,
    pending_task: Option<bool>,
    photo_id: Option<String>,
}

impl VecItemBuilder {
    pub fn chat_id(mut self, value: i64) -> Self {
        self.chat_id = Some(value);
        self
    }

    pub fn chat_name(mut self, value: impl Into<String>) -> Self {
        self.chat_name = Some(value.into());
        self
    }

    pub fn chat_type(mut self, value: TgChatType) -> Self {
        self.chat_type = Some(value);
        self
    }

    pub fn filter(mut self, value: TgChatFilter) -> Self {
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

    /// Consumes the builder and constructs a [`VecItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chat_id`](VecItemBuilder::chat_id)
    /// - [`chat_name`](VecItemBuilder::chat_name)
    /// - [`chat_type`](VecItemBuilder::chat_type)
    /// - [`is_enabled`](VecItemBuilder::is_enabled)
    /// - [`is_super_group`](VecItemBuilder::is_super_group)
    /// - [`pending_task`](VecItemBuilder::pending_task)
    pub fn build(self) -> Result<VecItem, BuildError> {
        Ok(VecItem {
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
