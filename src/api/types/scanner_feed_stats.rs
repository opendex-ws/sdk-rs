pub use crate::prelude::*;

/// Aggregate statistics for transactions included in a scanner feed, including total volume, transaction count, and fee totals.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ScannerFeedStats {
    /// Fees paid over the selected timeframe, broken down by kind.
    pub fees: ScannerFeedFeeTotals,
    /// Number of trades over the selected timeframe.
    pub transactions: i64,
    /// Total volume in USD over the selected timeframe.
    #[serde(with = "crate::core::number_serializers")]
    pub volume: f64,
    /// Exact decimal string for `volume`.
    #[serde(rename = "volumeStr")]
    pub volume_str: String,
}

impl ScannerFeedStats {
    pub fn builder() -> ScannerFeedStatsBuilder {
        <ScannerFeedStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerFeedStatsBuilder {
    fees: Option<ScannerFeedFeeTotals>,
    transactions: Option<i64>,
    volume: Option<f64>,
    volume_str: Option<String>,
}

impl ScannerFeedStatsBuilder {
    pub fn fees(mut self, value: ScannerFeedFeeTotals) -> Self {
        self.fees = Some(value);
        self
    }

    pub fn transactions(mut self, value: i64) -> Self {
        self.transactions = Some(value);
        self
    }

    pub fn volume(mut self, value: f64) -> Self {
        self.volume = Some(value);
        self
    }

    pub fn volume_str(mut self, value: impl Into<String>) -> Self {
        self.volume_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ScannerFeedStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fees`](ScannerFeedStatsBuilder::fees)
    /// - [`transactions`](ScannerFeedStatsBuilder::transactions)
    /// - [`volume`](ScannerFeedStatsBuilder::volume)
    /// - [`volume_str`](ScannerFeedStatsBuilder::volume_str)
    pub fn build(self) -> Result<ScannerFeedStats, BuildError> {
        Ok(ScannerFeedStats {
            fees: self.fees.ok_or_else(|| BuildError::missing_field("fees"))?,
            transactions: self
                .transactions
                .ok_or_else(|| BuildError::missing_field("transactions"))?,
            volume: self
                .volume
                .ok_or_else(|| BuildError::missing_field("volume"))?,
            volume_str: self
                .volume_str
                .ok_or_else(|| BuildError::missing_field("volume_str"))?,
        })
    }
}
