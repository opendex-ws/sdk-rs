pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SenderEntry {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub name: String,
}

impl SenderEntry {
    pub fn builder() -> SenderEntryBuilder {
        <SenderEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SenderEntryBuilder {
    id: Option<i64>,
    name: Option<String>,
}

impl SenderEntryBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SenderEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](SenderEntryBuilder::id)
    /// - [`name`](SenderEntryBuilder::name)
    pub fn build(self) -> Result<SenderEntry, BuildError> {
        Ok(SenderEntry {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
