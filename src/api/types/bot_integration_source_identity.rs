pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotIntegrationSourceIdentity {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller: Option<BotIntegrationCallerIdentity>,
    pub integration: BotIntegrationIdentity,
    #[serde(rename = "metaFilter")]
    pub meta_filter: Vec<BotIntegrationSourceIdentityMetaFilterItem>,
}

impl BotIntegrationSourceIdentity {
    pub fn builder() -> BotIntegrationSourceIdentityBuilder {
        <BotIntegrationSourceIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotIntegrationSourceIdentityBuilder {
    caller: Option<BotIntegrationCallerIdentity>,
    integration: Option<BotIntegrationIdentity>,
    meta_filter: Option<Vec<BotIntegrationSourceIdentityMetaFilterItem>>,
}

impl BotIntegrationSourceIdentityBuilder {
    pub fn caller(mut self, value: BotIntegrationCallerIdentity) -> Self {
        self.caller = Some(value);
        self
    }

    pub fn integration(mut self, value: BotIntegrationIdentity) -> Self {
        self.integration = Some(value);
        self
    }

    pub fn meta_filter(mut self, value: Vec<BotIntegrationSourceIdentityMetaFilterItem>) -> Self {
        self.meta_filter = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotIntegrationSourceIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`integration`](BotIntegrationSourceIdentityBuilder::integration)
    /// - [`meta_filter`](BotIntegrationSourceIdentityBuilder::meta_filter)
    pub fn build(self) -> Result<BotIntegrationSourceIdentity, BuildError> {
        Ok(BotIntegrationSourceIdentity {
            caller: self.caller,
            integration: self
                .integration
                .ok_or_else(|| BuildError::missing_field("integration"))?,
            meta_filter: self
                .meta_filter
                .ok_or_else(|| BuildError::missing_field("meta_filter"))?,
        })
    }
}
