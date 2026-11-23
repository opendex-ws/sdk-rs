pub use crate::prelude::*;

/// A Telegram chat the user has connected.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SyncChatsResponseChatsItem {
    /// Telegram’s 64-bit identifier for the chat. Use this value when referring to the chat in Telegram operations.
    #[serde(rename = "chatId")]
    pub chat_id: i64,
    /// Display name of the Telegram chat.
    #[serde(rename = "chatName")]
    pub chat_name: String,
    /// Telegram chat type: `GROUP`, `USER`, `BOT`, or `CHANNEL`.
    #[serde(rename = "chatType")]
    pub chat_type: TgChatType,
    /// Chat message-filter configuration. This field is `null` for chats returned by sync because they are newly discovered and not yet enabled or tracked. When populated elsewhere, it contains the chat’s filter identifier and message restrictions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<TgChatFilter>,
    /// Whether the chat is enabled as a Telegram watchlist source. Newly discovered chats returned by sync are always `false` and must be enabled separately before watchlist processing uses them.
    #[serde(rename = "isEnabled")]
    pub is_enabled: bool,
    /// Whether the Telegram chat is a supergroup.
    #[serde(rename = "isSuperGroup")]
    pub is_super_group: bool,
    /// Whether background Telegram chat processing is pending. Newly discovered chats returned by sync always have `false`; in managed-chat responses, `true` indicates that processing is in progress and returns to `false` when processing finishes or fails.
    #[serde(rename = "pendingTask")]
    pub pending_task: bool,
    /// Opaque Telegram photo identifier for the chat, or `null` when no photo identifier is available. This is not an image URL.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl SyncChatsResponseChatsItem {
    pub fn builder() -> SyncChatsResponseChatsItemBuilder {
        <SyncChatsResponseChatsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SyncChatsResponseChatsItemBuilder {
    chat_id: Option<i64>,
    chat_name: Option<String>,
    chat_type: Option<TgChatType>,
    filter: Option<TgChatFilter>,
    is_enabled: Option<bool>,
    is_super_group: Option<bool>,
    pending_task: Option<bool>,
    photo_id: Option<String>,
}

impl SyncChatsResponseChatsItemBuilder {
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

    /// Consumes the builder and constructs a [`SyncChatsResponseChatsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chat_id`](SyncChatsResponseChatsItemBuilder::chat_id)
    /// - [`chat_name`](SyncChatsResponseChatsItemBuilder::chat_name)
    /// - [`chat_type`](SyncChatsResponseChatsItemBuilder::chat_type)
    /// - [`is_enabled`](SyncChatsResponseChatsItemBuilder::is_enabled)
    /// - [`is_super_group`](SyncChatsResponseChatsItemBuilder::is_super_group)
    /// - [`pending_task`](SyncChatsResponseChatsItemBuilder::pending_task)
    pub fn build(self) -> Result<SyncChatsResponseChatsItem, BuildError> {
        Ok(SyncChatsResponseChatsItem {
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
