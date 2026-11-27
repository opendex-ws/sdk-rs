pub use crate::prelude::*;

/// Query parameters for avatar
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AvatarQueryRequest {
    /// Requested width, 1 to 256 pixels, rounded up to a supported size
    #[serde(skip_serializing_if = "Option::is_none")]
    pub w: Option<i64>,
    /// Requested height, 1 to 256 pixels, rounded up to a supported size
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h: Option<i64>,
    /// Resize fit: cover or contain. Defaults to cover
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit: Option<String>,
    /// Accepted image quality parameter, 1 to 100; output encoding uses the image service's standard quality
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<i64>,
}

impl AvatarQueryRequest {
    pub fn builder() -> AvatarQueryRequestBuilder {
        <AvatarQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AvatarQueryRequestBuilder {
    w: Option<i64>,
    h: Option<i64>,
    fit: Option<String>,
    q: Option<i64>,
}

impl AvatarQueryRequestBuilder {
    pub fn w(mut self, value: i64) -> Self {
        self.w = Some(value);
        self
    }

    pub fn h(mut self, value: i64) -> Self {
        self.h = Some(value);
        self
    }

    pub fn fit(mut self, value: impl Into<String>) -> Self {
        self.fit = Some(value.into());
        self
    }

    pub fn q(mut self, value: i64) -> Self {
        self.q = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AvatarQueryRequest`].
    pub fn build(self) -> Result<AvatarQueryRequest, BuildError> {
        Ok(AvatarQueryRequest {
            w: self.w,
            h: self.h,
            fit: self.fit,
            q: self.q,
        })
    }
}

