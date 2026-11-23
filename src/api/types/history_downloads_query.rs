pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct HistoryDownloadsQuery {
    pub chain: Chain,
    /// Inclusive range start, unix seconds.
    pub from: i64,
    pub kind: HistoryKind,
    /// Exclusive range end, unix seconds. Must be at or before now minus 30 days.
    pub to: i64,
}

impl HistoryDownloadsQuery {
    pub fn builder() -> HistoryDownloadsQueryBuilder {
        <HistoryDownloadsQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HistoryDownloadsQueryBuilder {
    chain: Option<Chain>,
    from: Option<i64>,
    kind: Option<HistoryKind>,
    to: Option<i64>,
}

impl HistoryDownloadsQueryBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn from(mut self, value: i64) -> Self {
        self.from = Some(value);
        self
    }

    pub fn kind(mut self, value: HistoryKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn to(mut self, value: i64) -> Self {
        self.to = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`HistoryDownloadsQuery`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](HistoryDownloadsQueryBuilder::chain)
    /// - [`from`](HistoryDownloadsQueryBuilder::from)
    /// - [`kind`](HistoryDownloadsQueryBuilder::kind)
    /// - [`to`](HistoryDownloadsQueryBuilder::to)
    pub fn build(self) -> Result<HistoryDownloadsQuery, BuildError> {
        Ok(HistoryDownloadsQuery {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
        })
    }
}
