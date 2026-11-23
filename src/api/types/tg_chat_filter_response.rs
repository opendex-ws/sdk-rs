pub use crate::prelude::*;

/// Response containing a Telegram chat’s current or updated message-filter configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgChatFilterResponse {
    /// Message-filter configuration for the chat.
    pub filter: TgChatFilter,
}

impl TgChatFilterResponse {
    pub fn builder() -> TgChatFilterResponseBuilder {
        <TgChatFilterResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgChatFilterResponseBuilder {
    filter: Option<TgChatFilter>,
}

impl TgChatFilterResponseBuilder {
    pub fn filter(mut self, value: TgChatFilter) -> Self {
        self.filter = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TgChatFilterResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`filter`](TgChatFilterResponseBuilder::filter)
    pub fn build(self) -> Result<TgChatFilterResponse, BuildError> {
        Ok(TgChatFilterResponse {
            filter: self
                .filter
                .ok_or_else(|| BuildError::missing_field("filter"))?,
        })
    }
}
