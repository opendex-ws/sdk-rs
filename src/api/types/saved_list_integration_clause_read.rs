pub use crate::prelude::*;

/// Identity-enriched read form of a saved-list integration clause. Writes use
/// [`SavedListIntegrationClause`] so names and photos never become persisted
/// configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SavedListIntegrationClauseRead {
    pub callers: Vec<SavedListIntegrationCallerIdentity>,
    pub integration: SavedListIntegrationIdentity,
    #[serde(rename = "metaFilter")]
    pub meta_filter: Vec<CustomMetaPredicate>,
}

impl SavedListIntegrationClauseRead {
    pub fn builder() -> SavedListIntegrationClauseReadBuilder {
        <SavedListIntegrationClauseReadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SavedListIntegrationClauseReadBuilder {
    callers: Option<Vec<SavedListIntegrationCallerIdentity>>,
    integration: Option<SavedListIntegrationIdentity>,
    meta_filter: Option<Vec<CustomMetaPredicate>>,
}

impl SavedListIntegrationClauseReadBuilder {
    pub fn callers(mut self, value: Vec<SavedListIntegrationCallerIdentity>) -> Self {
        self.callers = Some(value);
        self
    }

    pub fn integration(mut self, value: SavedListIntegrationIdentity) -> Self {
        self.integration = Some(value);
        self
    }

    pub fn meta_filter(mut self, value: Vec<CustomMetaPredicate>) -> Self {
        self.meta_filter = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SavedListIntegrationClauseRead`].
    /// This method will fail if any of the following fields are not set:
    /// - [`callers`](SavedListIntegrationClauseReadBuilder::callers)
    /// - [`integration`](SavedListIntegrationClauseReadBuilder::integration)
    /// - [`meta_filter`](SavedListIntegrationClauseReadBuilder::meta_filter)
    pub fn build(self) -> Result<SavedListIntegrationClauseRead, BuildError> {
        Ok(SavedListIntegrationClauseRead {
            callers: self
                .callers
                .ok_or_else(|| BuildError::missing_field("callers"))?,
            integration: self
                .integration
                .ok_or_else(|| BuildError::missing_field("integration"))?,
            meta_filter: self
                .meta_filter
                .ok_or_else(|| BuildError::missing_field("meta_filter"))?,
        })
    }
}
