pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct HistoryDownloadsResponse {
    pub chain: Chain,
    /// Earliest unix second this chain serves on this route. Null when the
    /// Chain has nothing here yet.
    #[serde(rename = "coverageStart")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage_start: Option<i64>,
    /// Unix seconds when every `url` stops working.
    #[serde(rename = "expiresAt")]
    pub expires_at: i64,
    pub from: i64,
    pub kind: HistoryKind,
    pub missing: Vec<HistoryMissingWindow>,
    pub objects: Vec<HistoryDownloadObject>,
    pub to: i64,
}

impl HistoryDownloadsResponse {
    pub fn builder() -> HistoryDownloadsResponseBuilder {
        <HistoryDownloadsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HistoryDownloadsResponseBuilder {
    chain: Option<Chain>,
    coverage_start: Option<i64>,
    expires_at: Option<i64>,
    from: Option<i64>,
    kind: Option<HistoryKind>,
    missing: Option<Vec<HistoryMissingWindow>>,
    objects: Option<Vec<HistoryDownloadObject>>,
    to: Option<i64>,
}

impl HistoryDownloadsResponseBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn coverage_start(mut self, value: i64) -> Self {
        self.coverage_start = Some(value);
        self
    }

    pub fn expires_at(mut self, value: i64) -> Self {
        self.expires_at = Some(value);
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

    pub fn missing(mut self, value: Vec<HistoryMissingWindow>) -> Self {
        self.missing = Some(value);
        self
    }

    pub fn objects(mut self, value: Vec<HistoryDownloadObject>) -> Self {
        self.objects = Some(value);
        self
    }

    pub fn to(mut self, value: i64) -> Self {
        self.to = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`HistoryDownloadsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](HistoryDownloadsResponseBuilder::chain)
    /// - [`expires_at`](HistoryDownloadsResponseBuilder::expires_at)
    /// - [`from`](HistoryDownloadsResponseBuilder::from)
    /// - [`kind`](HistoryDownloadsResponseBuilder::kind)
    /// - [`missing`](HistoryDownloadsResponseBuilder::missing)
    /// - [`objects`](HistoryDownloadsResponseBuilder::objects)
    /// - [`to`](HistoryDownloadsResponseBuilder::to)
    pub fn build(self) -> Result<HistoryDownloadsResponse, BuildError> {
        Ok(HistoryDownloadsResponse {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            coverage_start: self.coverage_start,
            expires_at: self
                .expires_at
                .ok_or_else(|| BuildError::missing_field("expires_at"))?,
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            missing: self
                .missing
                .ok_or_else(|| BuildError::missing_field("missing"))?,
            objects: self
                .objects
                .ok_or_else(|| BuildError::missing_field("objects"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
        })
    }
}
