pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MultiTokenResponse {
    #[serde(default)]
    pub data: Vec<Option<TokenInfoResponse>>,
}

impl MultiTokenResponse {
    pub fn builder() -> MultiTokenResponseBuilder {
        <MultiTokenResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MultiTokenResponseBuilder {
    data: Option<Vec<Option<TokenInfoResponse>>>,
}

impl MultiTokenResponseBuilder {
    pub fn data(mut self, value: Vec<Option<TokenInfoResponse>>) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MultiTokenResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](MultiTokenResponseBuilder::data)
    pub fn build(self) -> Result<MultiTokenResponse, BuildError> {
        Ok(MultiTokenResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
