pub use crate::prelude::*;

/// Identifies the saved list that was successfully deleted.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteListResponse {
    /// UUID of the deleted list.
    pub id: String,
}

impl DeleteListResponse {
    pub fn builder() -> DeleteListResponseBuilder {
        <DeleteListResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteListResponseBuilder {
    id: Option<String>,
}

impl DeleteListResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteListResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](DeleteListResponseBuilder::id)
    pub fn build(self) -> Result<DeleteListResponse, BuildError> {
        Ok(DeleteListResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
