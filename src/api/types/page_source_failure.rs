pub use crate::prelude::*;

/// Explains why retrieving a page source failed and whether retrying the request may succeed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PageSourceFailure {
    /// Failure category: unauthorized, notFound, dependencyUnavailable, timeout, or internal.
    pub reason: PageSourceFailureReason,
    /// Whether the client may retry the failed page-source request.
    pub retryable: bool,
}

impl PageSourceFailure {
    pub fn builder() -> PageSourceFailureBuilder {
        <PageSourceFailureBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PageSourceFailureBuilder {
    reason: Option<PageSourceFailureReason>,
    retryable: Option<bool>,
}

impl PageSourceFailureBuilder {
    pub fn reason(mut self, value: PageSourceFailureReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn retryable(mut self, value: bool) -> Self {
        self.retryable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PageSourceFailure`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](PageSourceFailureBuilder::reason)
    /// - [`retryable`](PageSourceFailureBuilder::retryable)
    pub fn build(self) -> Result<PageSourceFailure, BuildError> {
        Ok(PageSourceFailure {
            reason: self
                .reason
                .ok_or_else(|| BuildError::missing_field("reason"))?,
            retryable: self
                .retryable
                .ok_or_else(|| BuildError::missing_field("retryable"))?,
        })
    }
}
