pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProfilePictureRequest {
    /// Base64-encoded JPEG, PNG, WebP, or GIF, optionally with a `data:image/...;base64,` prefix. At most 5 MB and 256x256 pixels.
    #[serde(rename = "imageData")]
    pub image_data: String,
}

impl ProfilePictureRequest {
    pub fn builder() -> ProfilePictureRequestBuilder {
        <ProfilePictureRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfilePictureRequestBuilder {
    image_data: Option<String>,
}

impl ProfilePictureRequestBuilder {
    pub fn image_data(mut self, value: impl Into<String>) -> Self {
        self.image_data = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProfilePictureRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`image_data`](ProfilePictureRequestBuilder::image_data)
    pub fn build(self) -> Result<ProfilePictureRequest, BuildError> {
        Ok(ProfilePictureRequest {
            image_data: self
                .image_data
                .ok_or_else(|| BuildError::missing_field("image_data"))?,
        })
    }
}
