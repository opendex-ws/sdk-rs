pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TopicEntry {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub name: String,
}

impl TopicEntry {
    pub fn builder() -> TopicEntryBuilder {
        <TopicEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TopicEntryBuilder {
    id: Option<i64>,
    name: Option<String>,
}

impl TopicEntryBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TopicEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](TopicEntryBuilder::id)
    /// - [`name`](TopicEntryBuilder::name)
    pub fn build(self) -> Result<TopicEntry, BuildError> {
        Ok(TopicEntry {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
