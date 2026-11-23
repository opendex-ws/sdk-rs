pub use crate::prelude::*;

/// Metadata for a Telegram dialog returned by the chat-discovery flow, including its identity, display name, username, and chat classification.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DialogChatSerde {
    /// Telegram chat-type code: 0 for unspecified, 1 for user, 2 for bot, 3 for group, and 4 for channel. Handle other integer values for forward compatibility.
    #[serde(rename = "chatType")]
    pub chat_type: i64,
    /// Telegram chat identifier.
    pub id: i64,
    /// Whether the Telegram chat is a forum. `true` indicates forum status; `false` indicates that it is not a forum.
    #[serde(rename = "isForum")]
    pub is_forum: bool,
    /// Whether the Telegram chat is a supergroup.
    #[serde(rename = "isSuperGroup")]
    pub is_super_group: bool,
    /// Displayed name of the Telegram chat.
    pub name: String,
    /// Telegram chat username, or an empty string when no username is provided.
    pub username: String,
}

impl DialogChatSerde {
    pub fn builder() -> DialogChatSerdeBuilder {
        <DialogChatSerdeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DialogChatSerdeBuilder {
    chat_type: Option<i64>,
    id: Option<i64>,
    is_forum: Option<bool>,
    is_super_group: Option<bool>,
    name: Option<String>,
    username: Option<String>,
}

impl DialogChatSerdeBuilder {
    pub fn chat_type(mut self, value: i64) -> Self {
        self.chat_type = Some(value);
        self
    }

    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn is_forum(mut self, value: bool) -> Self {
        self.is_forum = Some(value);
        self
    }

    pub fn is_super_group(mut self, value: bool) -> Self {
        self.is_super_group = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DialogChatSerde`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chat_type`](DialogChatSerdeBuilder::chat_type)
    /// - [`id`](DialogChatSerdeBuilder::id)
    /// - [`is_forum`](DialogChatSerdeBuilder::is_forum)
    /// - [`is_super_group`](DialogChatSerdeBuilder::is_super_group)
    /// - [`name`](DialogChatSerdeBuilder::name)
    /// - [`username`](DialogChatSerdeBuilder::username)
    pub fn build(self) -> Result<DialogChatSerde, BuildError> {
        Ok(DialogChatSerde {
            chat_type: self
                .chat_type
                .ok_or_else(|| BuildError::missing_field("chat_type"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_forum: self
                .is_forum
                .ok_or_else(|| BuildError::missing_field("is_forum"))?,
            is_super_group: self
                .is_super_group
                .ok_or_else(|| BuildError::missing_field("is_super_group"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            username: self
                .username
                .ok_or_else(|| BuildError::missing_field("username"))?,
        })
    }
}
