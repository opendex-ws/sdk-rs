pub use crate::prelude::*;

/// A trade swap that is still in its pending lifecycle, including its identifiers, creation time, and current status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PendingTradeSwapRow {
    #[serde(flatten)]
    pub pending_trade_swap_base_fields: PendingTradeSwapBase,
    /// When the swap was created.
    #[serde(rename = "createdAt")]
    pub created_at: ReadableTimestamp,
    /// `PENDING` while the swap waits to be sent; `SUBMITTED` once it is in flight.
    pub status: PendingTradeSwapRowStatus,
    /// When the swap was sent. Present only for `SUBMITTED` swaps.
    #[serde(rename = "submittedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub submitted_at: Option<ReadableTimestamp>,
    /// On-chain transaction hash, once a `SUBMITTED` swap has one.
    #[serde(rename = "txHash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tx_hash: Option<String>,
}

impl PendingTradeSwapRow {
    pub fn builder() -> PendingTradeSwapRowBuilder {
        <PendingTradeSwapRowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PendingTradeSwapRowBuilder {
    pending_trade_swap_base_fields: Option<PendingTradeSwapBase>,
    created_at: Option<ReadableTimestamp>,
    status: Option<PendingTradeSwapRowStatus>,
    submitted_at: Option<ReadableTimestamp>,
    tx_hash: Option<String>,
}

impl PendingTradeSwapRowBuilder {
    pub fn pending_trade_swap_base_fields(mut self, value: PendingTradeSwapBase) -> Self {
        self.pending_trade_swap_base_fields = Some(value);
        self
    }

    pub fn created_at(mut self, value: ReadableTimestamp) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn status(mut self, value: PendingTradeSwapRowStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn submitted_at(mut self, value: ReadableTimestamp) -> Self {
        self.submitted_at = Some(value);
        self
    }

    pub fn tx_hash(mut self, value: impl Into<String>) -> Self {
        self.tx_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PendingTradeSwapRow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pending_trade_swap_base_fields`](PendingTradeSwapRowBuilder::pending_trade_swap_base_fields)
    /// - [`created_at`](PendingTradeSwapRowBuilder::created_at)
    /// - [`status`](PendingTradeSwapRowBuilder::status)
    pub fn build(self) -> Result<PendingTradeSwapRow, BuildError> {
        Ok(PendingTradeSwapRow {
            pending_trade_swap_base_fields: self
                .pending_trade_swap_base_fields
                .ok_or_else(|| BuildError::missing_field("pending_trade_swap_base_fields"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            submitted_at: self.submitted_at,
            tx_hash: self.tx_hash,
        })
    }
}
