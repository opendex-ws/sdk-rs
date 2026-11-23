pub use crate::prelude::*;

/// Metadata for a composite page response, including failures from individual data sources.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PageMeta {
    /// Sections that failed to load, each with a reason and whether retrying may help. Empty when everything loaded.
    #[serde(rename = "sourceFailures")]
    pub source_failures: HashMap<String, PageSourceFailure>,
}

impl PageMeta {
    pub fn builder() -> PageMetaBuilder {
        <PageMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PageMetaBuilder {
    source_failures: Option<HashMap<String, PageSourceFailure>>,
}

impl PageMetaBuilder {
    pub fn source_failures(mut self, value: HashMap<String, PageSourceFailure>) -> Self {
        self.source_failures = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PageMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`source_failures`](PageMetaBuilder::source_failures)
    pub fn build(self) -> Result<PageMeta, BuildError> {
        Ok(PageMeta {
            source_failures: self
                .source_failures
                .ok_or_else(|| BuildError::missing_field("source_failures"))?,
        })
    }
}
