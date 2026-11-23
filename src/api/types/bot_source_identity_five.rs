pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BotSourceIdentityFive {
    #[serde(flatten)]
    pub thesis_source_identity_fields: ThesisSourceIdentity,
    pub r#type: BotSourceIdentityFiveType,
}

impl BotSourceIdentityFive {
    pub fn builder() -> BotSourceIdentityFiveBuilder {
        <BotSourceIdentityFiveBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotSourceIdentityFiveBuilder {
    thesis_source_identity_fields: Option<ThesisSourceIdentity>,
    r#type: Option<BotSourceIdentityFiveType>,
}

impl BotSourceIdentityFiveBuilder {
    pub fn thesis_source_identity_fields(mut self, value: ThesisSourceIdentity) -> Self {
        self.thesis_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: BotSourceIdentityFiveType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotSourceIdentityFive`].
    /// This method will fail if any of the following fields are not set:
    /// - [`thesis_source_identity_fields`](BotSourceIdentityFiveBuilder::thesis_source_identity_fields)
    /// - [`r#type`](BotSourceIdentityFiveBuilder::r#type)
    pub fn build(self) -> Result<BotSourceIdentityFive, BuildError> {
        Ok(BotSourceIdentityFive {
            thesis_source_identity_fields: self
                .thesis_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("thesis_source_identity_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
