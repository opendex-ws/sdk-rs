pub use crate::prelude::*;

/// Query parameters for get_filter_fields
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetFilterFieldsQueryRequest {
    /// URL-encoded JSON-text array of at most 32 metadata field keys, with at most 8192 bytes after URL decoding. An empty array returns an empty fields array. Keys must be distinct without regard to ASCII case and must match the published key spelling. Each key must have been filterable in a published schema. Results include removed fields and are ordered by field key.
    #[serde(rename = "fieldKeys")]
    pub field_keys: String,
}

impl GetFilterFieldsQueryRequest {
    pub fn builder() -> GetFilterFieldsQueryRequestBuilder {
        <GetFilterFieldsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetFilterFieldsQueryRequestBuilder {
    field_keys: Option<String>,
}

impl GetFilterFieldsQueryRequestBuilder {
    pub fn field_keys(mut self, value: impl Into<String>) -> Self {
        self.field_keys = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetFilterFieldsQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`field_keys`](GetFilterFieldsQueryRequestBuilder::field_keys)
    pub fn build(self) -> Result<GetFilterFieldsQueryRequest, BuildError> {
        Ok(GetFilterFieldsQueryRequest {
            field_keys: self
                .field_keys
                .ok_or_else(|| BuildError::missing_field("field_keys"))?,
        })
    }
}
