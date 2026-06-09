pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MultiTokenRequest {
    #[serde(default)]
    pub tokens: Vec<MultiTokenLookup>,
}

impl MultiTokenRequest {
    pub fn builder() -> MultiTokenRequestBuilder {
        <MultiTokenRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MultiTokenRequestBuilder {
    tokens: Option<Vec<MultiTokenLookup>>,
}

impl MultiTokenRequestBuilder {
    pub fn tokens(mut self, value: Vec<MultiTokenLookup>) -> Self {
        self.tokens = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MultiTokenRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tokens`](MultiTokenRequestBuilder::tokens)
    pub fn build(self) -> Result<MultiTokenRequest, BuildError> {
        Ok(MultiTokenRequest {
            tokens: self
                .tokens
                .ok_or_else(|| BuildError::missing_field("tokens"))?,
        })
    }
}
