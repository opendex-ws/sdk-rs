pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct V2ScannerWsTokensPayload {
    #[serde(default)]
    pub pairs: Vec<ScannerPairResponse>,
    #[serde(default)]
    pub stats: ScannerStatsResponse,
    #[serde(rename = "totalRows")]
    #[serde(default)]
    pub total_rows: i64,
}

impl V2ScannerWsTokensPayload {
    pub fn builder() -> V2ScannerWsTokensPayloadBuilder {
        <V2ScannerWsTokensPayloadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V2ScannerWsTokensPayloadBuilder {
    pairs: Option<Vec<ScannerPairResponse>>,
    stats: Option<ScannerStatsResponse>,
    total_rows: Option<i64>,
}

impl V2ScannerWsTokensPayloadBuilder {
    pub fn pairs(mut self, value: Vec<ScannerPairResponse>) -> Self {
        self.pairs = Some(value);
        self
    }

    pub fn stats(mut self, value: ScannerStatsResponse) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn total_rows(mut self, value: i64) -> Self {
        self.total_rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`V2ScannerWsTokensPayload`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pairs`](V2ScannerWsTokensPayloadBuilder::pairs)
    /// - [`stats`](V2ScannerWsTokensPayloadBuilder::stats)
    /// - [`total_rows`](V2ScannerWsTokensPayloadBuilder::total_rows)
    pub fn build(self) -> Result<V2ScannerWsTokensPayload, BuildError> {
        Ok(V2ScannerWsTokensPayload {
            pairs: self
                .pairs
                .ok_or_else(|| BuildError::missing_field("pairs"))?,
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
            total_rows: self
                .total_rows
                .ok_or_else(|| BuildError::missing_field("total_rows"))?,
        })
    }
}
