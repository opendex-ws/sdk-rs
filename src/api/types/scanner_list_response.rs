pub use crate::prelude::*;

/// A scanner token snapshot containing token items, feed statistics, and opaque cursors for navigating adjacent pages.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ScannerListResponse {
    #[serde(flatten)]
    pub scanner_tokens_snapshot_fields: ScannerTokensSnapshot,
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
}

impl ScannerListResponse {
    pub fn builder() -> ScannerListResponseBuilder {
        <ScannerListResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerListResponseBuilder {
    scanner_tokens_snapshot_fields: Option<ScannerTokensSnapshot>,
    cursor_pagination_fields: Option<CursorPagination>,
}

impl ScannerListResponseBuilder {
    pub fn scanner_tokens_snapshot_fields(mut self, value: ScannerTokensSnapshot) -> Self {
        self.scanner_tokens_snapshot_fields = Some(value);
        self
    }

    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerListResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`scanner_tokens_snapshot_fields`](ScannerListResponseBuilder::scanner_tokens_snapshot_fields)
    /// - [`cursor_pagination_fields`](ScannerListResponseBuilder::cursor_pagination_fields)
    pub fn build(self) -> Result<ScannerListResponse, BuildError> {
        Ok(ScannerListResponse {
            scanner_tokens_snapshot_fields: self
                .scanner_tokens_snapshot_fields
                .ok_or_else(|| BuildError::missing_field("scanner_tokens_snapshot_fields"))?,
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
        })
    }
}
