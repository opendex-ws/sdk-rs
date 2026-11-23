pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalNumberFilterField {
    /// True if this field was optional in a published revision or was later removed. Only such fields support exists predicates. Absence before the field was first added does not set this flag. Does not state whether the active field is required.
    #[serde(rename = "everOptional")]
    pub ever_optional: bool,
    pub key: String,
    pub r#type: CustomSignalNumberFieldType,
}

impl CustomSignalNumberFilterField {
    pub fn builder() -> CustomSignalNumberFilterFieldBuilder {
        <CustomSignalNumberFilterFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalNumberFilterFieldBuilder {
    ever_optional: Option<bool>,
    key: Option<String>,
    r#type: Option<CustomSignalNumberFieldType>,
}

impl CustomSignalNumberFilterFieldBuilder {
    pub fn ever_optional(mut self, value: bool) -> Self {
        self.ever_optional = Some(value);
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: CustomSignalNumberFieldType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalNumberFilterField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ever_optional`](CustomSignalNumberFilterFieldBuilder::ever_optional)
    /// - [`key`](CustomSignalNumberFilterFieldBuilder::key)
    /// - [`r#type`](CustomSignalNumberFilterFieldBuilder::r#type)
    pub fn build(self) -> Result<CustomSignalNumberFilterField, BuildError> {
        Ok(CustomSignalNumberFilterField {
            ever_optional: self
                .ever_optional
                .ok_or_else(|| BuildError::missing_field("ever_optional"))?,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
