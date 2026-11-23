pub use crate::prelude::*;

/// A Telegram chat managed by the authenticated user, including synchronized metadata, watchlist status, its active filter, and whether filter processing is pending.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TgManagedChat {
    /// Telegram chat ID. Reuse it as the `chatId` path parameter.
    #[serde(rename = "chatId")]
    pub chat_id: i64,
    /// The current Telegram display name synchronized for this chat.
    #[serde(rename = "chatName")]
    pub chat_name: String,
    /// Telegram chat category: `GROUP`, `USER`, `BOT`, or `CHANNEL`. Supergroups use `GROUP` and are identified separately by `isSuperGroup`.
    #[serde(rename = "chatType")]
    pub chat_type: TgChatType,
    /// Active message filter for the chat, or `null` when the chat is disabled or has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<TgChatFilter>,
    /// Whether the chat feeds the watchlist. New chats start disabled.
    #[serde(rename = "isEnabled")]
    pub is_enabled: bool,
    /// Whether Telegram reports the chat as a supergroup. Supergroups still use `GROUP` for `chatType`.
    #[serde(rename = "isSuperGroup")]
    pub is_super_group: bool,
    /// Whether background work is still running after the chat was enabled or its filter changed.
    #[serde(rename = "pendingTask")]
    pub pending_task: bool,
    /// Telegram's opaque identifier for the chat avatar photo, or `null` when no photo identifier is available.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl TgManagedChat {
    pub fn builder() -> TgManagedChatBuilder {
        <TgManagedChatBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgManagedChatBuilder {
    chat_id: Option<i64>,
    chat_name: Option<String>,
    chat_type: Option<TgChatType>,
    filter: Option<TgChatFilter>,
    is_enabled: Option<bool>,
    is_super_group: Option<bool>,
    pending_task: Option<bool>,
    photo_id: Option<String>,
}

impl TgManagedChatBuilder {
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

    /// Consumes the builder and constructs a [`TgManagedChat`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chat_id`](TgManagedChatBuilder::chat_id)
    /// - [`chat_name`](TgManagedChatBuilder::chat_name)
    /// - [`chat_type`](TgManagedChatBuilder::chat_type)
    /// - [`is_enabled`](TgManagedChatBuilder::is_enabled)
    /// - [`is_super_group`](TgManagedChatBuilder::is_super_group)
    /// - [`pending_task`](TgManagedChatBuilder::pending_task)
    pub fn build(self) -> Result<TgManagedChat, BuildError> {
        Ok(TgManagedChat {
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
