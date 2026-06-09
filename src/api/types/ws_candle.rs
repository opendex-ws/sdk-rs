pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WsCandle {
    #[serde(default)]
    pub close: String,
    #[serde(default)]
    pub high: String,
    #[serde(default)]
    pub low: String,
    #[serde(default)]
    pub open: String,
    #[serde(default)]
    pub time: i64,
    #[serde(default)]
    pub volume: String,
}

impl WsCandle {
    pub fn builder() -> WsCandleBuilder {
        <WsCandleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsCandleBuilder {
    close: Option<String>,
    high: Option<String>,
    low: Option<String>,
    open: Option<String>,
    time: Option<i64>,
    volume: Option<String>,
}

impl WsCandleBuilder {
    pub fn close(mut self, value: impl Into<String>) -> Self {
        self.close = Some(value.into());
        self
    }

    pub fn high(mut self, value: impl Into<String>) -> Self {
        self.high = Some(value.into());
        self
    }

    pub fn low(mut self, value: impl Into<String>) -> Self {
        self.low = Some(value.into());
        self
    }

    pub fn open(mut self, value: impl Into<String>) -> Self {
        self.open = Some(value.into());
        self
    }

    pub fn time(mut self, value: i64) -> Self {
        self.time = Some(value);
        self
    }

    pub fn volume(mut self, value: impl Into<String>) -> Self {
        self.volume = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsCandle`].
    /// This method will fail if any of the following fields are not set:
    /// - [`close`](WsCandleBuilder::close)
    /// - [`high`](WsCandleBuilder::high)
    /// - [`low`](WsCandleBuilder::low)
    /// - [`open`](WsCandleBuilder::open)
    /// - [`time`](WsCandleBuilder::time)
    /// - [`volume`](WsCandleBuilder::volume)
    pub fn build(self) -> Result<WsCandle, BuildError> {
        Ok(WsCandle {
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
