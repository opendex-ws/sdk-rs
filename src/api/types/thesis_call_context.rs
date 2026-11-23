pub use crate::prelude::*;

/// The post that fired the list.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ThesisCallContext {
    #[serde(rename = "thesisId")]
    pub thesis_id: String,
    /// `PUMPFUN` or `FOMO`.
    #[serde(rename = "thesisSource")]
    pub thesis_source: String,
}

impl ThesisCallContext {
    pub fn builder() -> ThesisCallContextBuilder {
        <ThesisCallContextBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ThesisCallContextBuilder {
    thesis_id: Option<String>,
    thesis_source: Option<String>,
}

impl ThesisCallContextBuilder {
    pub fn thesis_id(mut self, value: impl Into<String>) -> Self {
        self.thesis_id = Some(value.into());
        self
    }

    pub fn thesis_source(mut self, value: impl Into<String>) -> Self {
        self.thesis_source = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ThesisCallContext`].
    /// This method will fail if any of the following fields are not set:
    /// - [`thesis_id`](ThesisCallContextBuilder::thesis_id)
    /// - [`thesis_source`](ThesisCallContextBuilder::thesis_source)
    pub fn build(self) -> Result<ThesisCallContext, BuildError> {
        Ok(ThesisCallContext {
            thesis_id: self
                .thesis_id
                .ok_or_else(|| BuildError::missing_field("thesis_id"))?,
            thesis_source: self
                .thesis_source
                .ok_or_else(|| BuildError::missing_field("thesis_source"))?,
        })
    }
}
