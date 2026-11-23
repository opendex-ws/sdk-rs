pub use crate::prelude::*;

/// A memepool page containing scanner results grouped into graduated, graduating, and new sections, with metadata about source failures.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MemepoolPageResponse {
    /// Tokens that have graduated, newest first. `null` when the phase fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graduated: Option<ScannerListResponse>,
    /// Tokens moving toward graduation, most progressed first. Tokens that already graduated are excluded. `null` when the phase fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graduating: Option<ScannerListResponse>,
    /// Page metadata, including failures reported by individual sources, to help assess whether the returned sections may be incomplete.
    pub meta: PageMeta,
    /// Newly launched tokens from supported launchpads, newest first, whether or not they have graduated. `null` when the phase fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new: Option<ScannerListResponse>,
}

impl MemepoolPageResponse {
    pub fn builder() -> MemepoolPageResponseBuilder {
        <MemepoolPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MemepoolPageResponseBuilder {
    graduated: Option<ScannerListResponse>,
    graduating: Option<ScannerListResponse>,
    meta: Option<PageMeta>,
    new: Option<ScannerListResponse>,
}

impl MemepoolPageResponseBuilder {
    pub fn graduated(mut self, value: ScannerListResponse) -> Self {
        self.graduated = Some(value);
        self
    }

    pub fn graduating(mut self, value: ScannerListResponse) -> Self {
        self.graduating = Some(value);
        self
    }

    pub fn meta(mut self, value: PageMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn new(mut self, value: ScannerListResponse) -> Self {
        self.new = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MemepoolPageResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`meta`](MemepoolPageResponseBuilder::meta)
    pub fn build(self) -> Result<MemepoolPageResponse, BuildError> {
        Ok(MemepoolPageResponse {
            graduated: self.graduated,
            graduating: self.graduating,
            meta: self.meta.ok_or_else(|| BuildError::missing_field("meta"))?,
            new: self.new,
        })
    }
}
