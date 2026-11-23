pub use crate::prelude::*;

/// Payload describing a user joining a chat, including the user's phone number and the details of the joined chat.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserJoinedChatSerde {
    /// Details of the chat that the user joined, including its identifier, name, type, username, and group or forum flags.
    pub chat: DialogChatSerde,
    /// Phone number of the Telegram account that joined the chat. Returned unchanged as `phoneNumber` in the WebSocket payload.
    #[serde(rename = "phoneNumber")]
    pub phone_number: String,
}

impl UserJoinedChatSerde {
    pub fn builder() -> UserJoinedChatSerdeBuilder {
        <UserJoinedChatSerdeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserJoinedChatSerdeBuilder {
    chat: Option<DialogChatSerde>,
    phone_number: Option<String>,
}

impl UserJoinedChatSerdeBuilder {
    pub fn chat(mut self, value: DialogChatSerde) -> Self {
        self.chat = Some(value);
        self
    }

    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UserJoinedChatSerde`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chat`](UserJoinedChatSerdeBuilder::chat)
    /// - [`phone_number`](UserJoinedChatSerdeBuilder::phone_number)
    pub fn build(self) -> Result<UserJoinedChatSerde, BuildError> {
        Ok(UserJoinedChatSerde {
            chat: self.chat.ok_or_else(|| BuildError::missing_field("chat"))?,
            phone_number: self
                .phone_number
                .ok_or_else(|| BuildError::missing_field("phone_number"))?,
        })
    }
}
