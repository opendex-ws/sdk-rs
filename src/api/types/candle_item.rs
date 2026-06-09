pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CandleItem {
    #[serde(default)]
    pub close: StringEncodedDecimal,
    #[serde(default)]
    pub high: StringEncodedDecimal,
    #[serde(default)]
    pub low: StringEncodedDecimal,
    #[serde(default)]
    pub open: StringEncodedDecimal,
    #[serde(default)]
    pub time: i64,
    #[serde(default)]
    pub volume: StringEncodedDecimal,
}

impl CandleItem {
    pub fn builder() -> CandleItemBuilder {
        <CandleItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CandleItemBuilder {
    close: Option<StringEncodedDecimal>,
    high: Option<StringEncodedDecimal>,
    low: Option<StringEncodedDecimal>,
    open: Option<StringEncodedDecimal>,
    time: Option<i64>,
    volume: Option<StringEncodedDecimal>,
}

impl CandleItemBuilder {
    pub fn close(mut self, value: StringEncodedDecimal) -> Self {
        self.close = Some(value);
        self
    }

    pub fn high(mut self, value: StringEncodedDecimal) -> Self {
        self.high = Some(value);
        self
    }

    pub fn low(mut self, value: StringEncodedDecimal) -> Self {
        self.low = Some(value);
        self
    }

    pub fn open(mut self, value: StringEncodedDecimal) -> Self {
        self.open = Some(value);
        self
    }

    pub fn time(mut self, value: i64) -> Self {
        self.time = Some(value);
        self
    }

    pub fn volume(mut self, value: StringEncodedDecimal) -> Self {
        self.volume = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CandleItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`close`](CandleItemBuilder::close)
    /// - [`high`](CandleItemBuilder::high)
    /// - [`low`](CandleItemBuilder::low)
    /// - [`open`](CandleItemBuilder::open)
    /// - [`time`](CandleItemBuilder::time)
    /// - [`volume`](CandleItemBuilder::volume)
    pub fn build(self) -> Result<CandleItem, BuildError> {
        Ok(CandleItem {
            close: self
                .close
                .ok_or_else(|| BuildError::missing_field("close"))?,
            high: self.high.ok_or_else(|| BuildError::missing_field("high"))?,
            low: self.low.ok_or_else(|| BuildError::missing_field("low"))?,
            open: self.open.ok_or_else(|| BuildError::missing_field("open"))?,
            time: self.time.ok_or_else(|| BuildError::missing_field("time"))?,
            volume: self
                .volume
                .ok_or_else(|| BuildError::missing_field("volume"))?,
        })
    }
}
