pub use crate::prelude::*;

/// WebSocket notification payload indicating that the title of a Telegram-connected chat has changed.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ChatTitleWasEditedSerde {
    /// Telegram chat identifier for the chat whose title changed.
    #[serde(rename = "chatId")]
    pub chat_id: i64,
    /// New title of the Telegram chat reported by this event.
    #[serde(rename = "newTitle")]
    pub new_title: String,
    /// Phone number identifying the Telegram account associated with the chat-title edit event.
    #[serde(rename = "phoneNumber")]
    pub phone_number: String,
}

impl ChatTitleWasEditedSerde {
    pub fn builder() -> ChatTitleWasEditedSerdeBuilder {
        <ChatTitleWasEditedSerdeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChatTitleWasEditedSerdeBuilder {
    chat_id: Option<i64>,
    new_title: Option<String>,
    phone_number: Option<String>,
}

impl ChatTitleWasEditedSerdeBuilder {
    pub fn chat_id(mut self, value: i64) -> Self {
        self.chat_id = Some(value);
        self
    }

    pub fn new_title(mut self, value: impl Into<String>) -> Self {
        self.new_title = Some(value.into());
        self
    }

    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ChatTitleWasEditedSerde`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chat_id`](ChatTitleWasEditedSerdeBuilder::chat_id)
    /// - [`new_title`](ChatTitleWasEditedSerdeBuilder::new_title)
    /// - [`phone_number`](ChatTitleWasEditedSerdeBuilder::phone_number)
    pub fn build(self) -> Result<ChatTitleWasEditedSerde, BuildError> {
        Ok(ChatTitleWasEditedSerde {
            chat_id: self
                .chat_id
                .ok_or_else(|| BuildError::missing_field("chat_id"))?,
            new_title: self
                .new_title
                .ok_or_else(|| BuildError::missing_field("new_title"))?,
            phone_number: self
                .phone_number
                .ok_or_else(|| BuildError::missing_field("phone_number"))?,
        })
    }
}
