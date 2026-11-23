pub use crate::prelude::*;

/// Snapshot of scanner token records and aggregate activity statistics for the selected query or view.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ScannerTokensSnapshot {
    /// Volume, trade count, and fees across every matching token, not just this page.
    pub stats: ScannerFeedStats,
    /// Scanner rows for the requested page.
    pub tokens: Vec<ScannerItem>,
}

impl ScannerTokensSnapshot {
    pub fn builder() -> ScannerTokensSnapshotBuilder {
        <ScannerTokensSnapshotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerTokensSnapshotBuilder {
    stats: Option<ScannerFeedStats>,
    tokens: Option<Vec<ScannerItem>>,
}

impl ScannerTokensSnapshotBuilder {
    pub fn stats(mut self, value: ScannerFeedStats) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn tokens(mut self, value: Vec<ScannerItem>) -> Self {
        self.tokens = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerTokensSnapshot`].
    /// This method will fail if any of the following fields are not set:
    /// - [`stats`](ScannerTokensSnapshotBuilder::stats)
    /// - [`tokens`](ScannerTokensSnapshotBuilder::tokens)
    pub fn build(self) -> Result<ScannerTokensSnapshot, BuildError> {
        Ok(ScannerTokensSnapshot {
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
            tokens: self
                .tokens
                .ok_or_else(|| BuildError::missing_field("tokens"))?,
        })
    }
}
