pub use crate::prelude::*;

/// A token snapshot together with the data points used to display its sparkline.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScannerItem {
    #[serde(flatten)]
    pub token_snapshot_base_fields: TokenSnapshotBase,
    #[serde(rename = "devAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_address: Option<Address>,
    /// Up to 20 price samples in USD over the last 24 hours, oldest first. Outlier swaps are left out.
    pub sparkline: Vec<ScannerItemSparklineItem>,
}

impl ScannerItem {
    pub fn builder() -> ScannerItemBuilder {
        <ScannerItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerItemBuilder {
    token_snapshot_base_fields: Option<TokenSnapshotBase>,
    dev_address: Option<Address>,
    sparkline: Option<Vec<ScannerItemSparklineItem>>,
}

impl ScannerItemBuilder {
    pub fn token_snapshot_base_fields(mut self, value: TokenSnapshotBase) -> Self {
        self.token_snapshot_base_fields = Some(value);
        self
    }

    pub fn dev_address(mut self, value: Address) -> Self {
        self.dev_address = Some(value);
        self
    }

    pub fn sparkline(mut self, value: Vec<ScannerItemSparklineItem>) -> Self {
        self.sparkline = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_snapshot_base_fields`](ScannerItemBuilder::token_snapshot_base_fields)
    /// - [`sparkline`](ScannerItemBuilder::sparkline)
    pub fn build(self) -> Result<ScannerItem, BuildError> {
        Ok(ScannerItem {
            token_snapshot_base_fields: self
                .token_snapshot_base_fields
                .ok_or_else(|| BuildError::missing_field("token_snapshot_base_fields"))?,
            dev_address: self.dev_address,
            sparkline: self
                .sparkline
                .ok_or_else(|| BuildError::missing_field("sparkline"))?,
        })
    }
}
