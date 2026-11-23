pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BotSourceIdentityZero {
    #[serde(flatten)]
    pub bot_integration_source_identity_fields: BotIntegrationSourceIdentity,
    pub r#type: BotSourceIdentityZeroType,
}

impl BotSourceIdentityZero {
    pub fn builder() -> BotSourceIdentityZeroBuilder {
        <BotSourceIdentityZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotSourceIdentityZeroBuilder {
    bot_integration_source_identity_fields: Option<BotIntegrationSourceIdentity>,
    r#type: Option<BotSourceIdentityZeroType>,
}

impl BotSourceIdentityZeroBuilder {
    pub fn bot_integration_source_identity_fields(
        mut self,
        value: BotIntegrationSourceIdentity,
    ) -> Self {
        self.bot_integration_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: BotSourceIdentityZeroType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotSourceIdentityZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bot_integration_source_identity_fields`](BotSourceIdentityZeroBuilder::bot_integration_source_identity_fields)
    /// - [`r#type`](BotSourceIdentityZeroBuilder::r#type)
    pub fn build(self) -> Result<BotSourceIdentityZero, BuildError> {
        Ok(BotSourceIdentityZero {
            bot_integration_source_identity_fields: self
                .bot_integration_source_identity_fields
                .ok_or_else(|| {
                    BuildError::missing_field("bot_integration_source_identity_fields")
                })?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
