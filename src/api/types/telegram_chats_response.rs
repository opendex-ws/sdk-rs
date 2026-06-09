pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TelegramChatsResponse {
    #[serde(default)]
    pub data: Vec<TelegramChatResponse>,
}

impl TelegramChatsResponse {
    pub fn builder() -> TelegramChatsResponseBuilder {
        <TelegramChatsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TelegramChatsResponseBuilder {
    data: Option<Vec<TelegramChatResponse>>,
}

impl TelegramChatsResponseBuilder {
    pub fn data(mut self, value: Vec<TelegramChatResponse>) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TelegramChatsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](TelegramChatsResponseBuilder::data)
    pub fn build(self) -> Result<TelegramChatsResponse, BuildError> {
        Ok(TelegramChatsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
