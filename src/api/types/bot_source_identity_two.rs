pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BotSourceIdentityTwo {
    #[serde(flatten)]
    pub tg_source_identity_fields: TgSourceIdentity,
    pub r#type: BotSourceIdentityTwoType,
}

impl BotSourceIdentityTwo {
    pub fn builder() -> BotSourceIdentityTwoBuilder {
        <BotSourceIdentityTwoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotSourceIdentityTwoBuilder {
    tg_source_identity_fields: Option<TgSourceIdentity>,
    r#type: Option<BotSourceIdentityTwoType>,
}

impl BotSourceIdentityTwoBuilder {
    pub fn tg_source_identity_fields(mut self, value: TgSourceIdentity) -> Self {
        self.tg_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: BotSourceIdentityTwoType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotSourceIdentityTwo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tg_source_identity_fields`](BotSourceIdentityTwoBuilder::tg_source_identity_fields)
    /// - [`r#type`](BotSourceIdentityTwoBuilder::r#type)
    pub fn build(self) -> Result<BotSourceIdentityTwo, BuildError> {
        Ok(BotSourceIdentityTwo {
            tg_source_identity_fields: self
                .tg_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("tg_source_identity_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
