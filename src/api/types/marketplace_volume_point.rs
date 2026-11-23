pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketplaceVolumePoint {
    /// Unix epoch milliseconds.
    pub timestamp: i64,
    /// ISO 8601 timestamp string.
    #[serde(rename = "timestampStr")]
    pub timestamp_str: String,
    /// rounded plain number token for this decimal field.
    #[serde(rename = "volumeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub volume_usd: f64,
    /// Exact unrounded plain decimal string for this decimal field.
    #[serde(rename = "volumeUsdStr")]
    pub volume_usd_str: String,
}

impl MarketplaceVolumePoint {
    pub fn builder() -> MarketplaceVolumePointBuilder {
        <MarketplaceVolumePointBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplaceVolumePointBuilder {
    timestamp: Option<i64>,
    timestamp_str: Option<String>,
    volume_usd: Option<f64>,
    volume_usd_str: Option<String>,
}

impl MarketplaceVolumePointBuilder {
    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.timestamp_str = Some(value.into());
        self
    }

    pub fn volume_usd(mut self, value: f64) -> Self {
        self.volume_usd = Some(value);
        self
    }

    pub fn volume_usd_str(mut self, value: impl Into<String>) -> Self {
        self.volume_usd_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MarketplaceVolumePoint`].
    /// This method will fail if any of the following fields are not set:
    /// - [`timestamp`](MarketplaceVolumePointBuilder::timestamp)
    /// - [`timestamp_str`](MarketplaceVolumePointBuilder::timestamp_str)
    /// - [`volume_usd`](MarketplaceVolumePointBuilder::volume_usd)
    /// - [`volume_usd_str`](MarketplaceVolumePointBuilder::volume_usd_str)
    pub fn build(self) -> Result<MarketplaceVolumePoint, BuildError> {
        Ok(MarketplaceVolumePoint {
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            timestamp_str: self
                .timestamp_str
                .ok_or_else(|| BuildError::missing_field("timestamp_str"))?,
            volume_usd: self
                .volume_usd
                .ok_or_else(|| BuildError::missing_field("volume_usd"))?,
            volume_usd_str: self
                .volume_usd_str
                .ok_or_else(|| BuildError::missing_field("volume_usd_str"))?,
        })
    }
}
