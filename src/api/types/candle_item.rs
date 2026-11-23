pub use crate::prelude::*;

/// OHLC candle for one bucket of the selected timeframe and mode. `time` is the bucket start in Unix epoch seconds, and `volumeUsd` is total traded volume in USD. Each decimal value is provided as a rounded numeric representation and an exact, unrounded decimal string companion.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CandleItem {
    /// Value at the end of the interval.
    #[serde(with = "crate::core::number_serializers")]
    pub close: f64,
    /// Exact decimal string for `close`.
    #[serde(rename = "closeStr")]
    pub close_str: String,
    /// Highest value during the interval.
    #[serde(with = "crate::core::number_serializers")]
    pub high: f64,
    /// Exact decimal string for `high`.
    #[serde(rename = "highStr")]
    pub high_str: String,
    /// Lowest value during the interval.
    #[serde(with = "crate::core::number_serializers")]
    pub low: f64,
    /// Exact decimal string for `low`.
    #[serde(rename = "lowStr")]
    pub low_str: String,
    /// Value at the start of the interval.
    #[serde(with = "crate::core::number_serializers")]
    pub open: f64,
    /// Exact decimal string for `open`.
    #[serde(rename = "openStr")]
    pub open_str: String,
    /// Start of the interval, as Unix epoch seconds aligned to `timeframe`.
    pub time: i64,
    /// Volume traded during the interval, in USD.
    #[serde(rename = "volumeUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub volume_usd: f64,
    /// Exact decimal string for `volumeUsd`.
    #[serde(rename = "volumeUsdStr")]
    pub volume_usd_str: String,
}

impl CandleItem {
    pub fn builder() -> CandleItemBuilder {
        <CandleItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CandleItemBuilder {
    close: Option<f64>,
    close_str: Option<String>,
    high: Option<f64>,
    high_str: Option<String>,
    low: Option<f64>,
    low_str: Option<String>,
    open: Option<f64>,
    open_str: Option<String>,
    time: Option<i64>,
    volume_usd: Option<f64>,
    volume_usd_str: Option<String>,
}

impl CandleItemBuilder {
    pub fn close(mut self, value: f64) -> Self {
        self.close = Some(value);
        self
    }

    pub fn close_str(mut self, value: impl Into<String>) -> Self {
        self.close_str = Some(value.into());
        self
    }

    pub fn high(mut self, value: f64) -> Self {
        self.high = Some(value);
        self
    }

    pub fn high_str(mut self, value: impl Into<String>) -> Self {
        self.high_str = Some(value.into());
        self
    }

    pub fn low(mut self, value: f64) -> Self {
        self.low = Some(value);
        self
    }

    pub fn low_str(mut self, value: impl Into<String>) -> Self {
        self.low_str = Some(value.into());
        self
    }

    pub fn open(mut self, value: f64) -> Self {
        self.open = Some(value);
        self
    }

    pub fn open_str(mut self, value: impl Into<String>) -> Self {
        self.open_str = Some(value.into());
        self
    }

    pub fn time(mut self, value: i64) -> Self {
        self.time = Some(value);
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

    /// Consumes the builder and constructs a [`CandleItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`close`](CandleItemBuilder::close)
    /// - [`close_str`](CandleItemBuilder::close_str)
    /// - [`high`](CandleItemBuilder::high)
    /// - [`high_str`](CandleItemBuilder::high_str)
    /// - [`low`](CandleItemBuilder::low)
    /// - [`low_str`](CandleItemBuilder::low_str)
    /// - [`open`](CandleItemBuilder::open)
    /// - [`open_str`](CandleItemBuilder::open_str)
    /// - [`time`](CandleItemBuilder::time)
    /// - [`volume_usd`](CandleItemBuilder::volume_usd)
    /// - [`volume_usd_str`](CandleItemBuilder::volume_usd_str)
    pub fn build(self) -> Result<CandleItem, BuildError> {
        Ok(CandleItem {
            close: self
                .close
                .ok_or_else(|| BuildError::missing_field("close"))?,
            close_str: self
                .close_str
                .ok_or_else(|| BuildError::missing_field("close_str"))?,
            high: self.high.ok_or_else(|| BuildError::missing_field("high"))?,
            high_str: self
                .high_str
                .ok_or_else(|| BuildError::missing_field("high_str"))?,
            low: self.low.ok_or_else(|| BuildError::missing_field("low"))?,
            low_str: self
                .low_str
                .ok_or_else(|| BuildError::missing_field("low_str"))?,
            open: self.open.ok_or_else(|| BuildError::missing_field("open"))?,
            open_str: self
                .open_str
                .ok_or_else(|| BuildError::missing_field("open_str"))?,
            time: self.time.ok_or_else(|| BuildError::missing_field("time"))?,
            volume_usd: self
                .volume_usd
                .ok_or_else(|| BuildError::missing_field("volume_usd"))?,
            volume_usd_str: self
                .volume_usd_str
                .ok_or_else(|| BuildError::missing_field("volume_usd_str"))?,
        })
    }
}
