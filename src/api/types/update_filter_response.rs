pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateFilterResponse {
    #[serde(default)]
    pub id: String,
}

impl UpdateFilterResponse {
    pub fn builder() -> UpdateFilterResponseBuilder {
        <UpdateFilterResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateFilterResponseBuilder {
    id: Option<String>,
}

impl UpdateFilterResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateFilterResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](UpdateFilterResponseBuilder::id)
    pub fn build(self) -> Result<UpdateFilterResponse, BuildError> {
        Ok(UpdateFilterResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
