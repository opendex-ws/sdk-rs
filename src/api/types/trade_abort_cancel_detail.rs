pub use crate::prelude::*;

/// WebSocket lifecycle detail for an abort or cancellation, including the action, affected swap IDs, and whether tracking stopped.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeAbortCancelDetail {
    /// What happened: `ABORT` aborted swaps but kept tracking, `CANCEL` stopped tracking, and `ABORT_ALL` did both.
    pub action: TradeAbortCancelDetailAction,
    /// Swaps the abort or cancellation covered. Empty for a tracking-only `CANCEL`.
    #[serde(rename = "swapIds")]
    pub swap_ids: Vec<i64>,
    /// Whether trade tracking stopped. `false` for `ABORT`, `true` for `CANCEL` and `ABORT_ALL`.
    #[serde(rename = "trackingStopped")]
    pub tracking_stopped: bool,
}

impl TradeAbortCancelDetail {
    pub fn builder() -> TradeAbortCancelDetailBuilder {
        <TradeAbortCancelDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeAbortCancelDetailBuilder {
    action: Option<TradeAbortCancelDetailAction>,
    swap_ids: Option<Vec<i64>>,
    tracking_stopped: Option<bool>,
}

impl TradeAbortCancelDetailBuilder {
    pub fn action(mut self, value: TradeAbortCancelDetailAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn swap_ids(mut self, value: Vec<i64>) -> Self {
        self.swap_ids = Some(value);
        self
    }

    pub fn tracking_stopped(mut self, value: bool) -> Self {
        self.tracking_stopped = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeAbortCancelDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](TradeAbortCancelDetailBuilder::action)
    /// - [`swap_ids`](TradeAbortCancelDetailBuilder::swap_ids)
    /// - [`tracking_stopped`](TradeAbortCancelDetailBuilder::tracking_stopped)
    pub fn build(self) -> Result<TradeAbortCancelDetail, BuildError> {
        Ok(TradeAbortCancelDetail {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            swap_ids: self
                .swap_ids
                .ok_or_else(|| BuildError::missing_field("swap_ids"))?,
            tracking_stopped: self
                .tracking_stopped
                .ok_or_else(|| BuildError::missing_field("tracking_stopped"))?,
        })
    }
}
