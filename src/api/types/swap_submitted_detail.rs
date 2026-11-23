pub use crate::prelude::*;

/// Details of a swap-submission update, including the swap ID, direction, submission time, and optional on-chain transaction hash.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SwapSubmittedDetail {
    /// The swap direction: `BUY` buys the token, and `SELL` sells the token.
    pub side: SwapSubmittedDetailSide,
    /// When the swap was submitted.
    #[serde(rename = "submittedAt")]
    pub submitted_at: ReadableTimestamp,
    /// Identifier of the submitted swap. Falls back to the trade's first pending swap on the same side.
    #[serde(rename = "swapId")]
    pub swap_id: i64,
    /// On-chain transaction hash for the swap. Omitted when it is not known, including for target-triggered sells.
    #[serde(rename = "txHash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tx_hash: Option<String>,
}

impl SwapSubmittedDetail {
    pub fn builder() -> SwapSubmittedDetailBuilder {
        <SwapSubmittedDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SwapSubmittedDetailBuilder {
    side: Option<SwapSubmittedDetailSide>,
    submitted_at: Option<ReadableTimestamp>,
    swap_id: Option<i64>,
    tx_hash: Option<String>,
}

impl SwapSubmittedDetailBuilder {
    pub fn side(mut self, value: SwapSubmittedDetailSide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn submitted_at(mut self, value: ReadableTimestamp) -> Self {
        self.submitted_at = Some(value);
        self
    }

    pub fn swap_id(mut self, value: i64) -> Self {
        self.swap_id = Some(value);
        self
    }

    pub fn tx_hash(mut self, value: impl Into<String>) -> Self {
        self.tx_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SwapSubmittedDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`side`](SwapSubmittedDetailBuilder::side)
    /// - [`submitted_at`](SwapSubmittedDetailBuilder::submitted_at)
    /// - [`swap_id`](SwapSubmittedDetailBuilder::swap_id)
    pub fn build(self) -> Result<SwapSubmittedDetail, BuildError> {
        Ok(SwapSubmittedDetail {
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            submitted_at: self
                .submitted_at
                .ok_or_else(|| BuildError::missing_field("submitted_at"))?,
            swap_id: self
                .swap_id
                .ok_or_else(|| BuildError::missing_field("swap_id"))?,
            tx_hash: self.tx_hash,
        })
    }
}
