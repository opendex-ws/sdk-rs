pub use crate::prelude::*;

/// Metadata identifying the Telegram chat event represented by the message.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TgActionMeta {
    /// Identifies the Telegram chat event: `USER_JOINED_CHAT`, `USER_LEFT_CHAT`, or `CHAT_TITLE_WAS_EDITED`.
    pub action: TgActionKind,
}

impl TgActionMeta {
    pub fn builder() -> TgActionMetaBuilder {
        <TgActionMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgActionMetaBuilder {
    action: Option<TgActionKind>,
}

impl TgActionMetaBuilder {
    pub fn action(mut self, value: TgActionKind) -> Self {
        self.action = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TgActionMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](TgActionMetaBuilder::action)
    pub fn build(self) -> Result<TgActionMeta, BuildError> {
        Ok(TgActionMeta {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
        })
    }
}
