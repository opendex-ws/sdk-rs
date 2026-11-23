pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistListTriggerSourceTwo {
    #[serde(flatten)]
    pub tg_source_identity_fields: TgSourceIdentity,
    #[serde(flatten)]
    pub tg_call_context_fields: TgCallContext,
    /// Identifies this as a Telegram source; always `TG` in this variant.
    pub r#type: WatchlistListTriggerSourceTwoType,
}

impl WatchlistListTriggerSourceTwo {
    pub fn builder() -> WatchlistListTriggerSourceTwoBuilder {
        <WatchlistListTriggerSourceTwoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistListTriggerSourceTwoBuilder {
    tg_source_identity_fields: Option<TgSourceIdentity>,
    tg_call_context_fields: Option<TgCallContext>,
    r#type: Option<WatchlistListTriggerSourceTwoType>,
}

impl WatchlistListTriggerSourceTwoBuilder {
    pub fn tg_source_identity_fields(mut self, value: TgSourceIdentity) -> Self {
        self.tg_source_identity_fields = Some(value);
        self
    }

    pub fn tg_call_context_fields(mut self, value: TgCallContext) -> Self {
        self.tg_call_context_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: WatchlistListTriggerSourceTwoType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistListTriggerSourceTwo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tg_source_identity_fields`](WatchlistListTriggerSourceTwoBuilder::tg_source_identity_fields)
    /// - [`tg_call_context_fields`](WatchlistListTriggerSourceTwoBuilder::tg_call_context_fields)
    /// - [`r#type`](WatchlistListTriggerSourceTwoBuilder::r#type)
    pub fn build(self) -> Result<WatchlistListTriggerSourceTwo, BuildError> {
        Ok(WatchlistListTriggerSourceTwo {
            tg_source_identity_fields: self
                .tg_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("tg_source_identity_fields"))?,
            tg_call_context_fields: self
                .tg_call_context_fields
                .ok_or_else(|| BuildError::missing_field("tg_call_context_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
