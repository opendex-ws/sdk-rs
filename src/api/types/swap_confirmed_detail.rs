pub use crate::prelude::*;

/// Details of a confirmed token swap, including its identifier and direction, with optional historical target and transaction-hash details.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SwapConfirmedDetail {
    /// Direction of the confirmed swap: `BUY` means the token was bought, and `SELL` means it was sold.
    pub side: SwapConfirmedDetailSide,
    /// Identifier of the swap represented by the `SWAP_CONFIRMED` event.
    #[serde(rename = "swapId")]
    pub swap_id: i64,
    /// The target that triggered this swap, when one did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<TradeSwapTargetSnapshot>,
    /// on-chain transaction hash for the confirmed swap. Omitted when no transaction hash is available.
    #[serde(rename = "txHash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tx_hash: Option<String>,
}

impl SwapConfirmedDetail {
    pub fn builder() -> SwapConfirmedDetailBuilder {
        <SwapConfirmedDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SwapConfirmedDetailBuilder {
    side: Option<SwapConfirmedDetailSide>,
    swap_id: Option<i64>,
    target: Option<TradeSwapTargetSnapshot>,
    tx_hash: Option<String>,
}

impl SwapConfirmedDetailBuilder {
    pub fn side(mut self, value: SwapConfirmedDetailSide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn swap_id(mut self, value: i64) -> Self {
        self.swap_id = Some(value);
        self
    }

    pub fn target(mut self, value: TradeSwapTargetSnapshot) -> Self {
        self.target = Some(value);
        self
    }

    pub fn tx_hash(mut self, value: impl Into<String>) -> Self {
        self.tx_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SwapConfirmedDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`side`](SwapConfirmedDetailBuilder::side)
    /// - [`swap_id`](SwapConfirmedDetailBuilder::swap_id)
    pub fn build(self) -> Result<SwapConfirmedDetail, BuildError> {
        Ok(SwapConfirmedDetail {
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            swap_id: self
                .swap_id
                .ok_or_else(|| BuildError::missing_field("swap_id"))?,
            target: self.target,
            tx_hash: self.tx_hash,
        })
    }
}
