pub use crate::prelude::*;

/// Request to create a saved scanner list with its display name, token-filter criteria, and optional image.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateListSourceRequest {
    /// Base64 image for the list, optionally with a data-URI prefix. JPEG, PNG, WebP, or GIF, at most 5 MB and 256x256 pixels. On create, omission or `null` means no image. On update, omission preserves the current image, `null` removes it, and new data replaces it.
    #[serde(rename = "imageData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_data: Option<String>,
    /// Name of the saved scanner list.
    pub name: String,
    /// Token criteria saved with the list, in the same shape returned on read.
    #[serde(rename = "tokenFilter")]
    pub token_filter: TokenFilter,
}

impl CreateListSourceRequest {
    pub fn builder() -> CreateListSourceRequestBuilder {
        <CreateListSourceRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateListSourceRequestBuilder {
    image_data: Option<String>,
    name: Option<String>,
    token_filter: Option<TokenFilter>,
}

impl CreateListSourceRequestBuilder {
    pub fn image_data(mut self, value: impl Into<String>) -> Self {
        self.image_data = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn token_filter(mut self, value: TokenFilter) -> Self {
        self.token_filter = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateListSourceRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](CreateListSourceRequestBuilder::name)
    /// - [`token_filter`](CreateListSourceRequestBuilder::token_filter)
    pub fn build(self) -> Result<CreateListSourceRequest, BuildError> {
        Ok(CreateListSourceRequest {
            image_data: self.image_data,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            token_filter: self
                .token_filter
                .ok_or_else(|| BuildError::missing_field("token_filter"))?,
        })
    }
}
