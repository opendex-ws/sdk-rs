pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct IdResponse {
    #[serde(default)]
    pub id: String,
}

impl IdResponse {
    pub fn builder() -> IdResponseBuilder {
        <IdResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IdResponseBuilder {
    id: Option<String>,
}

impl IdResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`IdResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](IdResponseBuilder::id)
    pub fn build(self) -> Result<IdResponse, BuildError> {
        Ok(IdResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
