pub use crate::prelude::*;

/// Payload for a Telegram user-left-chat event, identifying the affected Telegram account by phone number and the chat it left.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserLeftChatSerde {
    /// ID of the Telegram chat that the associated account left. Use it with `phoneNumber` to identify the affected chat in a USER_TG_ACTION event.
    #[serde(rename = "chatId")]
    pub chat_id: i64,
    /// Phone number identifying the Telegram account associated with this user-left-chat event. Treat it as an opaque string; no canonical formatting or normalization is defined.
    #[serde(rename = "phoneNumber")]
    pub phone_number: String,
}

impl UserLeftChatSerde {
    pub fn builder() -> UserLeftChatSerdeBuilder {
        <UserLeftChatSerdeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserLeftChatSerdeBuilder {
    chat_id: Option<i64>,
    phone_number: Option<String>,
}

impl UserLeftChatSerdeBuilder {
    pub fn chat_id(mut self, value: i64) -> Self {
        self.chat_id = Some(value);
        self
    }

    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UserLeftChatSerde`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chat_id`](UserLeftChatSerdeBuilder::chat_id)
    /// - [`phone_number`](UserLeftChatSerdeBuilder::phone_number)
    pub fn build(self) -> Result<UserLeftChatSerde, BuildError> {
        Ok(UserLeftChatSerde {
            chat_id: self
                .chat_id
                .ok_or_else(|| BuildError::missing_field("chat_id"))?,
            phone_number: self
                .phone_number
                .ok_or_else(|| BuildError::missing_field("phone_number"))?,
        })
    }
}
