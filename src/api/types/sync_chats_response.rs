pub use crate::prelude::*;

/// Response from `POST /manage/tg/chats/sync` containing only chats newly discovered during synchronization, not the complete chat inventory.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SyncChatsResponse {
    /// Chats newly found by the sync, not the whole inventory.
    pub chats: Vec<SyncChatsResponseChatsItem>,
}

impl SyncChatsResponse {
    pub fn builder() -> SyncChatsResponseBuilder {
        <SyncChatsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SyncChatsResponseBuilder {
    chats: Option<Vec<SyncChatsResponseChatsItem>>,
}

impl SyncChatsResponseBuilder {
    pub fn chats(mut self, value: Vec<SyncChatsResponseChatsItem>) -> Self {
        self.chats = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SyncChatsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chats`](SyncChatsResponseBuilder::chats)
    pub fn build(self) -> Result<SyncChatsResponse, BuildError> {
        Ok(SyncChatsResponse {
            chats: self
                .chats
                .ok_or_else(|| BuildError::missing_field("chats"))?,
        })
    }
}
