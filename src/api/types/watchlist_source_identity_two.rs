pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistSourceIdentityTwo {
    #[serde(flatten)]
    pub tg_source_identity_fields: TgSourceIdentity,
    /// Identifies this object as a Telegram source; always `TG`.
    pub r#type: WatchlistSourceIdentityTwoType,
}

impl WatchlistSourceIdentityTwo {
    pub fn builder() -> WatchlistSourceIdentityTwoBuilder {
        <WatchlistSourceIdentityTwoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceIdentityTwoBuilder {
    tg_source_identity_fields: Option<TgSourceIdentity>,
    r#type: Option<WatchlistSourceIdentityTwoType>,
}

impl WatchlistSourceIdentityTwoBuilder {
    pub fn tg_source_identity_fields(mut self, value: TgSourceIdentity) -> Self {
        self.tg_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: WatchlistSourceIdentityTwoType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceIdentityTwo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tg_source_identity_fields`](WatchlistSourceIdentityTwoBuilder::tg_source_identity_fields)
    /// - [`r#type`](WatchlistSourceIdentityTwoBuilder::r#type)
    pub fn build(self) -> Result<WatchlistSourceIdentityTwo, BuildError> {
        Ok(WatchlistSourceIdentityTwo {
            tg_source_identity_fields: self
                .tg_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("tg_source_identity_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
