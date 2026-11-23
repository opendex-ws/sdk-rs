pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistSourceIdentityFive {
    #[serde(flatten)]
    pub thesis_source_identity_fields: ThesisSourceIdentity,
    pub r#type: WatchlistSourceIdentityFiveType,
}

impl WatchlistSourceIdentityFive {
    pub fn builder() -> WatchlistSourceIdentityFiveBuilder {
        <WatchlistSourceIdentityFiveBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceIdentityFiveBuilder {
    thesis_source_identity_fields: Option<ThesisSourceIdentity>,
    r#type: Option<WatchlistSourceIdentityFiveType>,
}

impl WatchlistSourceIdentityFiveBuilder {
    pub fn thesis_source_identity_fields(mut self, value: ThesisSourceIdentity) -> Self {
        self.thesis_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: WatchlistSourceIdentityFiveType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceIdentityFive`].
    /// This method will fail if any of the following fields are not set:
    /// - [`thesis_source_identity_fields`](WatchlistSourceIdentityFiveBuilder::thesis_source_identity_fields)
    /// - [`r#type`](WatchlistSourceIdentityFiveBuilder::r#type)
    pub fn build(self) -> Result<WatchlistSourceIdentityFive, BuildError> {
        Ok(WatchlistSourceIdentityFive {
            thesis_source_identity_fields: self
                .thesis_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("thesis_source_identity_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
