pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SavedListIntegrationClause {
    /// Allowed callers. An empty list means any caller in the integration.
    #[serde(rename = "callerIds")]
    pub caller_ids: Vec<String>,
    /// Integration that supplies the calls.
    #[serde(rename = "integrationId")]
    pub integration_id: String,
    /// Metadata predicates enforced by saved-list and scanner evaluation.
    #[serde(rename = "metaFilter")]
    pub meta_filter: Vec<CustomMetaPredicate>,
}

impl SavedListIntegrationClause {
    pub fn builder() -> SavedListIntegrationClauseBuilder {
        <SavedListIntegrationClauseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SavedListIntegrationClauseBuilder {
    caller_ids: Option<Vec<String>>,
    integration_id: Option<String>,
    meta_filter: Option<Vec<CustomMetaPredicate>>,
}

impl SavedListIntegrationClauseBuilder {
    pub fn caller_ids(mut self, value: Vec<String>) -> Self {
        self.caller_ids = Some(value);
        self
    }

    pub fn integration_id(mut self, value: impl Into<String>) -> Self {
        self.integration_id = Some(value.into());
        self
    }

    pub fn meta_filter(mut self, value: Vec<CustomMetaPredicate>) -> Self {
        self.meta_filter = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SavedListIntegrationClause`].
    /// This method will fail if any of the following fields are not set:
    /// - [`caller_ids`](SavedListIntegrationClauseBuilder::caller_ids)
    /// - [`integration_id`](SavedListIntegrationClauseBuilder::integration_id)
    /// - [`meta_filter`](SavedListIntegrationClauseBuilder::meta_filter)
    pub fn build(self) -> Result<SavedListIntegrationClause, BuildError> {
        Ok(SavedListIntegrationClause {
            caller_ids: self
                .caller_ids
                .ok_or_else(|| BuildError::missing_field("caller_ids"))?,
            integration_id: self
                .integration_id
                .ok_or_else(|| BuildError::missing_field("integration_id"))?,
            meta_filter: self
                .meta_filter
                .ok_or_else(|| BuildError::missing_field("meta_filter"))?,
        })
    }
}
