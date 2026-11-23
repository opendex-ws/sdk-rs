pub use crate::prelude::*;

/// Telegram chat filter configuration with its stable filter identifier.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgChatFilter {
    #[serde(flatten)]
    pub tg_chat_filter_config_fields: TgChatFilterConfig,
    /// Stable identifier of the Telegram chat filter, returned when the filter is read or updated.
    #[serde(rename = "filterId")]
    pub filter_id: String,
}

impl TgChatFilter {
    pub fn builder() -> TgChatFilterBuilder {
        <TgChatFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgChatFilterBuilder {
    tg_chat_filter_config_fields: Option<TgChatFilterConfig>,
    filter_id: Option<String>,
}

impl TgChatFilterBuilder {
    pub fn tg_chat_filter_config_fields(mut self, value: TgChatFilterConfig) -> Self {
        self.tg_chat_filter_config_fields = Some(value);
        self
    }

    pub fn filter_id(mut self, value: impl Into<String>) -> Self {
        self.filter_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TgChatFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tg_chat_filter_config_fields`](TgChatFilterBuilder::tg_chat_filter_config_fields)
    /// - [`filter_id`](TgChatFilterBuilder::filter_id)
    pub fn build(self) -> Result<TgChatFilter, BuildError> {
        Ok(TgChatFilter {
            tg_chat_filter_config_fields: self
                .tg_chat_filter_config_fields
                .ok_or_else(|| BuildError::missing_field("tg_chat_filter_config_fields"))?,
            filter_id: self
                .filter_id
                .ok_or_else(|| BuildError::missing_field("filter_id"))?,
        })
    }
}
