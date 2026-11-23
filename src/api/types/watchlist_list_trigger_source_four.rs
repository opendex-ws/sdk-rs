pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistListTriggerSourceFour {
    #[serde(flatten)]
    pub thesis_source_identity_fields: ThesisSourceIdentity,
    #[serde(flatten)]
    pub thesis_call_context_fields: ThesisCallContext,
    pub r#type: WatchlistListTriggerSourceFourType,
}

impl WatchlistListTriggerSourceFour {
    pub fn builder() -> WatchlistListTriggerSourceFourBuilder {
        <WatchlistListTriggerSourceFourBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistListTriggerSourceFourBuilder {
    thesis_source_identity_fields: Option<ThesisSourceIdentity>,
    thesis_call_context_fields: Option<ThesisCallContext>,
    r#type: Option<WatchlistListTriggerSourceFourType>,
}

impl WatchlistListTriggerSourceFourBuilder {
    pub fn thesis_source_identity_fields(mut self, value: ThesisSourceIdentity) -> Self {
        self.thesis_source_identity_fields = Some(value);
        self
    }

    pub fn thesis_call_context_fields(mut self, value: ThesisCallContext) -> Self {
        self.thesis_call_context_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: WatchlistListTriggerSourceFourType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistListTriggerSourceFour`].
    /// This method will fail if any of the following fields are not set:
    /// - [`thesis_source_identity_fields`](WatchlistListTriggerSourceFourBuilder::thesis_source_identity_fields)
    /// - [`thesis_call_context_fields`](WatchlistListTriggerSourceFourBuilder::thesis_call_context_fields)
    /// - [`r#type`](WatchlistListTriggerSourceFourBuilder::r#type)
    pub fn build(self) -> Result<WatchlistListTriggerSourceFour, BuildError> {
        Ok(WatchlistListTriggerSourceFour {
            thesis_source_identity_fields: self
                .thesis_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("thesis_source_identity_fields"))?,
            thesis_call_context_fields: self
                .thesis_call_context_fields
                .ok_or_else(|| BuildError::missing_field("thesis_call_context_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
