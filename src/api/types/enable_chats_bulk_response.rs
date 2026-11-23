pub use crate::prelude::*;

/// Response containing the inventory rows for the chats processed by the bulk-enable operation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EnableChatsBulkResponse {
    /// One row for each requested chat, after the chats are enabled.
    pub chats: Vec<EnableChatsBulkResponseChatsItem>,
}

impl EnableChatsBulkResponse {
    pub fn builder() -> EnableChatsBulkResponseBuilder {
        <EnableChatsBulkResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EnableChatsBulkResponseBuilder {
    chats: Option<Vec<EnableChatsBulkResponseChatsItem>>,
}

impl EnableChatsBulkResponseBuilder {
    pub fn chats(mut self, value: Vec<EnableChatsBulkResponseChatsItem>) -> Self {
        self.chats = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EnableChatsBulkResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chats`](EnableChatsBulkResponseBuilder::chats)
    pub fn build(self) -> Result<EnableChatsBulkResponse, BuildError> {
        Ok(EnableChatsBulkResponse {
            chats: self
                .chats
                .ok_or_else(|| BuildError::missing_field("chats"))?,
        })
    }
}
