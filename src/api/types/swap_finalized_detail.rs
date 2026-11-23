pub use crate::prelude::*;

/// Payload for a lifecycle event emitted after a swap has been submitted and confirmed and has reached on-chain finality.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SwapFinalizedDetail {
    /// Whether the swap was a buy or a sell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<SwapFinalizedDetailSide>,
    /// Identifier of the finalized swap, matching the one in `SWAP_CONFIRMED`
    /// so a client can reconcile the two events. Omitted when the finalize
    /// message carries no swap identifiers.
    #[serde(rename = "swapId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_id: Option<i64>,
    /// Identifier of the trade whose swap has reached on-chain finality.
    #[serde(rename = "tradeId")]
    pub trade_id: i64,
    /// Hash of the transaction that settled the swap.
    #[serde(rename = "txHash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tx_hash: Option<String>,
}

impl SwapFinalizedDetail {
    pub fn builder() -> SwapFinalizedDetailBuilder {
        <SwapFinalizedDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SwapFinalizedDetailBuilder {
    side: Option<SwapFinalizedDetailSide>,
    swap_id: Option<i64>,
    trade_id: Option<i64>,
    tx_hash: Option<String>,
}

impl SwapFinalizedDetailBuilder {
    pub fn side(mut self, value: SwapFinalizedDetailSide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn swap_id(mut self, value: i64) -> Self {
        self.swap_id = Some(value);
        self
    }

    pub fn trade_id(mut self, value: i64) -> Self {
        self.trade_id = Some(value);
        self
    }

    pub fn tx_hash(mut self, value: impl Into<String>) -> Self {
        self.tx_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SwapFinalizedDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_id`](SwapFinalizedDetailBuilder::trade_id)
    pub fn build(self) -> Result<SwapFinalizedDetail, BuildError> {
        Ok(SwapFinalizedDetail {
            side: self.side,
            swap_id: self.swap_id,
            trade_id: self
                .trade_id
                .ok_or_else(|| BuildError::missing_field("trade_id"))?,
            tx_hash: self.tx_hash,
        })
    }
}
