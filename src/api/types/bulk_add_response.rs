pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BulkAddResponse {
    #[serde(default)]
    pub ids: Vec<String>,
}

impl BulkAddResponse {
    pub fn builder() -> BulkAddResponseBuilder {
        <BulkAddResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkAddResponseBuilder {
    ids: Option<Vec<String>>,
}

impl BulkAddResponseBuilder {
    pub fn ids(mut self, value: Vec<String>) -> Self {
        self.ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkAddResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ids`](BulkAddResponseBuilder::ids)
    pub fn build(self) -> Result<BulkAddResponse, BuildError> {
        Ok(BulkAddResponse {
            ids: self.ids.ok_or_else(|| BuildError::missing_field("ids"))?,
        })
    }
}
