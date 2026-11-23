pub use crate::prelude::*;

/// Identifies the bot successfully deleted by the operation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteBotResponse {
    /// Identifier of the deleted bot.
    pub id: String,
}

impl DeleteBotResponse {
    pub fn builder() -> DeleteBotResponseBuilder {
        <DeleteBotResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteBotResponseBuilder {
    id: Option<String>,
}

impl DeleteBotResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteBotResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](DeleteBotResponseBuilder::id)
    pub fn build(self) -> Result<DeleteBotResponse, BuildError> {
        Ok(DeleteBotResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
