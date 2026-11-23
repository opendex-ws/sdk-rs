pub use crate::prelude::*;

/// Query parameters for history_downloads
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct HistoryDownloadsQueryRequest {
    pub chain: Chain,
    pub kind: HistoryKind,
    /// Inclusive range start, unix seconds.
    pub from: i64,
    /// Exclusive range end, unix seconds. Must be at or before now minus 30 days.
    pub to: i64,
}

impl HistoryDownloadsQueryRequest {
    pub fn builder() -> HistoryDownloadsQueryRequestBuilder {
        <HistoryDownloadsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HistoryDownloadsQueryRequestBuilder {
    chain: Option<Chain>,
    kind: Option<HistoryKind>,
    from: Option<i64>,
    to: Option<i64>,
}

impl HistoryDownloadsQueryRequestBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn kind(mut self, value: HistoryKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn from(mut self, value: i64) -> Self {
        self.from = Some(value);
        self
    }

    pub fn to(mut self, value: i64) -> Self {
        self.to = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`HistoryDownloadsQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](HistoryDownloadsQueryRequestBuilder::chain)
    /// - [`kind`](HistoryDownloadsQueryRequestBuilder::kind)
    /// - [`from`](HistoryDownloadsQueryRequestBuilder::from)
    /// - [`to`](HistoryDownloadsQueryRequestBuilder::to)
    pub fn build(self) -> Result<HistoryDownloadsQueryRequest, BuildError> {
        Ok(HistoryDownloadsQueryRequest {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
        })
    }
}
