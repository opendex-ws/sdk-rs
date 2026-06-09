pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TelegramChatCaller {
    #[serde(rename = "chatId")]
    #[serde(default)]
    pub chat_id: i64,
    #[serde(rename = "chatName")]
    #[serde(default)]
    pub chat_name: String,
    #[serde(default)]
    pub filters: Vec<TelegramChatFilter>,
    #[serde(rename = "isEnabled")]
    #[serde(default)]
    pub is_enabled: bool,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl TelegramChatCaller {
    pub fn builder() -> TelegramChatCallerBuilder {
        <TelegramChatCallerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TelegramChatCallerBuilder {
    chat_id: Option<i64>,
    chat_name: Option<String>,
    filters: Option<Vec<TelegramChatFilter>>,
    is_enabled: Option<bool>,
    photo_id: Option<String>,
}

impl TelegramChatCallerBuilder {
    pub fn chat_id(mut self, value: i64) -> Self {
        self.chat_id = Some(value);
        self
    }

    pub fn chat_name(mut self, value: impl Into<String>) -> Self {
        self.chat_name = Some(value.into());
        self
    }

    pub fn filters(mut self, value: Vec<TelegramChatFilter>) -> Self {
        self.filters = Some(value);
        self
    }

    pub fn is_enabled(mut self, value: bool) -> Self {
        self.is_enabled = Some(value);
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TelegramChatCaller`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chat_id`](TelegramChatCallerBuilder::chat_id)
    /// - [`chat_name`](TelegramChatCallerBuilder::chat_name)
    /// - [`filters`](TelegramChatCallerBuilder::filters)
    /// - [`is_enabled`](TelegramChatCallerBuilder::is_enabled)
    pub fn build(self) -> Result<TelegramChatCaller, BuildError> {
        Ok(TelegramChatCaller {
            chat_id: self
                .chat_id
                .ok_or_else(|| BuildError::missing_field("chat_id"))?,
            chat_name: self
                .chat_name
                .ok_or_else(|| BuildError::missing_field("chat_name"))?,
            filters: self
                .filters
                .ok_or_else(|| BuildError::missing_field("filters"))?,
            is_enabled: self
                .is_enabled
                .ok_or_else(|| BuildError::missing_field("is_enabled"))?,
            photo_id: self.photo_id,
        })
    }
}
