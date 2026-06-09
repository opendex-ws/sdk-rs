pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserLeftChatSerde {
    #[serde(rename = "chatId")]
    #[serde(default)]
    pub chat_id: i64,
    #[serde(rename = "phoneNumber")]
    #[serde(default)]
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
