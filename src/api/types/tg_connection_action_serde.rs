pub use crate::prelude::*;

/// Telegram connection action details for a user joining a chat, leaving a chat, or editing a chat title.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgConnectionActionSerde {
    /// Telegram connection action details, or `null` when no action is available. When present, exactly one of `userJoinedChat`, `userLeftChat`, or `chatTitleWasEdited` is populated. A user-joined-chat action without chat data converts to `null`, and actions with `null` data are not published as `USER_TG_ACTION` events. Published `USER_TG_ACTION` frames expose the selected action data directly and identify its variant in `meta.action`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<TgConnectionActionDataSerde>,
}

impl TgConnectionActionSerde {
    pub fn builder() -> TgConnectionActionSerdeBuilder {
        <TgConnectionActionSerdeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgConnectionActionSerdeBuilder {
    action: Option<TgConnectionActionDataSerde>,
}

impl TgConnectionActionSerdeBuilder {
    pub fn action(mut self, value: TgConnectionActionDataSerde) -> Self {
        self.action = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TgConnectionActionSerde`].
    pub fn build(self) -> Result<TgConnectionActionSerde, BuildError> {
        Ok(TgConnectionActionSerde {
            action: self.action,
        })
    }
}
