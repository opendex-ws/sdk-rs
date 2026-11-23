pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct HistoryMissingWindow {
    #[serde(rename = "windowEnd")]
    pub window_end: i64,
    #[serde(rename = "windowStart")]
    pub window_start: i64,
}

impl HistoryMissingWindow {
    pub fn builder() -> HistoryMissingWindowBuilder {
        <HistoryMissingWindowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HistoryMissingWindowBuilder {
    window_end: Option<i64>,
    window_start: Option<i64>,
}

impl HistoryMissingWindowBuilder {
    pub fn window_end(mut self, value: i64) -> Self {
        self.window_end = Some(value);
        self
    }

    pub fn window_start(mut self, value: i64) -> Self {
        self.window_start = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`HistoryMissingWindow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`window_end`](HistoryMissingWindowBuilder::window_end)
    /// - [`window_start`](HistoryMissingWindowBuilder::window_start)
    pub fn build(self) -> Result<HistoryMissingWindow, BuildError> {
        Ok(HistoryMissingWindow {
            window_end: self
                .window_end
                .ok_or_else(|| BuildError::missing_field("window_end"))?,
            window_start: self
                .window_start
                .ok_or_else(|| BuildError::missing_field("window_start"))?,
        })
    }
}
