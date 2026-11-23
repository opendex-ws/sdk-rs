pub use crate::prelude::*;

/// Details of a supported Telegram connection event. For a supported event, exactly one event field is populated and the others are `null`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgConnectionActionDataSerde {
    /// Details of a Telegram chat-title edit, including the account phone number, chat ID, and new title. `null` when this object does not represent a chat-title edit.
    #[serde(rename = "chatTitleWasEdited")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_title_was_edited: Option<ChatTitleWasEditedSerde>,
    /// Details of a Telegram account joining a chat, including the account phone number and chat details. `null` when this object does not represent a user-joined-chat event.
    #[serde(rename = "userJoinedChat")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_joined_chat: Option<UserJoinedChatSerde>,
    /// Details of a Telegram account leaving a chat, including the account phone number and chat ID. `null` when this object does not represent a user-left-chat event.
    #[serde(rename = "userLeftChat")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_left_chat: Option<UserLeftChatSerde>,
}

impl TgConnectionActionDataSerde {
    pub fn builder() -> TgConnectionActionDataSerdeBuilder {
        <TgConnectionActionDataSerdeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgConnectionActionDataSerdeBuilder {
    chat_title_was_edited: Option<ChatTitleWasEditedSerde>,
    user_joined_chat: Option<UserJoinedChatSerde>,
    user_left_chat: Option<UserLeftChatSerde>,
}

impl TgConnectionActionDataSerdeBuilder {
    pub fn chat_title_was_edited(mut self, value: ChatTitleWasEditedSerde) -> Self {
        self.chat_title_was_edited = Some(value);
        self
    }

    pub fn user_joined_chat(mut self, value: UserJoinedChatSerde) -> Self {
        self.user_joined_chat = Some(value);
        self
    }

    pub fn user_left_chat(mut self, value: UserLeftChatSerde) -> Self {
        self.user_left_chat = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TgConnectionActionDataSerde`].
    pub fn build(self) -> Result<TgConnectionActionDataSerde, BuildError> {
        Ok(TgConnectionActionDataSerde {
            chat_title_was_edited: self.chat_title_was_edited,
            user_joined_chat: self.user_joined_chat,
            user_left_chat: self.user_left_chat,
        })
    }
}
