pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenFilterTweetCount {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
}

impl TokenFilterTweetCount {
    pub fn builder() -> TokenFilterTweetCountBuilder {
        <TokenFilterTweetCountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenFilterTweetCountBuilder {
    max: Option<i64>,
    min: Option<i64>,
}

impl TokenFilterTweetCountBuilder {
    pub fn max(mut self, value: i64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: i64) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenFilterTweetCount`].
    pub fn build(self) -> Result<TokenFilterTweetCount, BuildError> {
        Ok(TokenFilterTweetCount {
            max: self.max,
            min: self.min,
        })
    }
}
