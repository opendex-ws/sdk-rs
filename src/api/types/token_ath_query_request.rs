pub use crate::prelude::*;

/// Query parameters for token_ath
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenAthQueryRequest {
    /// Start of the window, as Unix epoch seconds. Defaults to the creation time of the resolved token or pair.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<i64>,
}

impl TokenAthQueryRequest {
    pub fn builder() -> TokenAthQueryRequestBuilder {
        <TokenAthQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenAthQueryRequestBuilder {
    since: Option<i64>,
}

impl TokenAthQueryRequestBuilder {
    pub fn since(mut self, value: i64) -> Self {
        self.since = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenAthQueryRequest`].
    pub fn build(self) -> Result<TokenAthQueryRequest, BuildError> {
        Ok(TokenAthQueryRequest {
            since: self.since,
        })
    }
}

