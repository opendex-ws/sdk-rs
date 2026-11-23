pub use crate::prelude::*;

/// Identifies the profile picture successfully uploaded for the authenticated user.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProfilePictureResponse {
    /// Identifier of the uploaded picture. Fetch it from `/v2/avatar/{photoId}`.
    #[serde(rename = "photoId")]
    pub photo_id: String,
}

impl ProfilePictureResponse {
    pub fn builder() -> ProfilePictureResponseBuilder {
        <ProfilePictureResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfilePictureResponseBuilder {
    photo_id: Option<String>,
}

impl ProfilePictureResponseBuilder {
    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProfilePictureResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`photo_id`](ProfilePictureResponseBuilder::photo_id)
    pub fn build(self) -> Result<ProfilePictureResponse, BuildError> {
        Ok(ProfilePictureResponse {
            photo_id: self
                .photo_id
                .ok_or_else(|| BuildError::missing_field("photo_id"))?,
        })
    }
}
