pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgConnectionActionDataSerde {
    #[serde(rename = "chatTitleWasEdited")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_title_was_edited: Option<ChatTitleWasEditedSerde>,
    #[serde(rename = "userJoinedChat")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_joined_chat: Option<UserJoinedChatSerde>,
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
