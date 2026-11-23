pub use crate::prelude::*;

/// A Telegram chat the user has connected.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct EnableChatsBulkResponseChatsItem {
    /// Telegram chat identifier.
    #[serde(rename = "chatId")]
    pub chat_id: i64,
    /// Displayed name of the Telegram chat.
    #[serde(rename = "chatName")]
    pub chat_name: String,
    /// Telegram chat type: `GROUP`, `USER`, `BOT`, or `CHANNEL`.
    #[serde(rename = "chatType")]
    pub chat_type: TgChatType,
    /// Active Telegram message-filter configuration for the chat, or `null` when the chat is disabled or has no active filter. An empty `senders` or `topics` list means that restriction is unrestricted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<TgChatFilter>,
    /// Whether the Telegram chat is currently enabled.
    #[serde(rename = "isEnabled")]
    pub is_enabled: bool,
    /// Whether the Telegram chat is a supergroup.
    #[serde(rename = "isSuperGroup")]
    pub is_super_group: bool,
    /// Whether asynchronous Telegram message-history processing is pending for the chat. Enabling a chat starts processing in the background, so the immediate response may report `false` before processing begins. The flag is cleared after processing succeeds or fails; `false` does not distinguish between those outcomes.
    #[serde(rename = "pendingTask")]
    pub pending_task: bool,
    /// Opaque Telegram identifier for the chat’s current photo, or `null` when the chat has no photo identifier.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl EnableChatsBulkResponseChatsItem {
    pub fn builder() -> EnableChatsBulkResponseChatsItemBuilder {
        <EnableChatsBulkResponseChatsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EnableChatsBulkResponseChatsItemBuilder {
    chat_id: Option<i64>,
    chat_name: Option<String>,
    chat_type: Option<TgChatType>,
    filter: Option<TgChatFilter>,
    is_enabled: Option<bool>,
    is_super_group: Option<bool>,
    pending_task: Option<bool>,
    photo_id: Option<String>,
}

impl EnableChatsBulkResponseChatsItemBuilder {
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

    /// Consumes the builder and constructs a [`EnableChatsBulkResponseChatsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chat_id`](EnableChatsBulkResponseChatsItemBuilder::chat_id)
    /// - [`chat_name`](EnableChatsBulkResponseChatsItemBuilder::chat_name)
    /// - [`chat_type`](EnableChatsBulkResponseChatsItemBuilder::chat_type)
    /// - [`is_enabled`](EnableChatsBulkResponseChatsItemBuilder::is_enabled)
    /// - [`is_super_group`](EnableChatsBulkResponseChatsItemBuilder::is_super_group)
    /// - [`pending_task`](EnableChatsBulkResponseChatsItemBuilder::pending_task)
    pub fn build(self) -> Result<EnableChatsBulkResponseChatsItem, BuildError> {
        Ok(EnableChatsBulkResponseChatsItem {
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
