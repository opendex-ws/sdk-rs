pub use crate::prelude::*;

/// Details of a confirmed quick swap, including its direction, token, amounts spent and received, total fee in SOL, trading-slot address, and message discriminator.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SolSwapQuickConfirmDetail {
    /// Total swap fee in SOL, including transaction, system, and affiliate fees.
    #[serde(with = "crate::core::number_serializers")]
    pub fee: f64,
    /// Message discriminator for this detail object; always `SWAP_QUICK_CONFIRM`.
    #[serde(rename = "messageType")]
    pub message_type: SolSwapQuickConfirmDetailMessageType,
    /// Amount received: tokens on a `BUY`, SOL on a `SELL`.
    #[serde(with = "crate::core::number_serializers")]
    pub received: f64,
    /// Address of the trading slot the swap ran from. With `tokenAddress` and `swapType` it identifies the pending trade.
    #[serde(rename = "slotAddress")]
    pub slot_address: String,
    /// Amount spent: SOL on a `BUY`, tokens on a `SELL`.
    #[serde(with = "crate::core::number_serializers")]
    pub spent: f64,
    /// Swap direction: `BUY` means buying the token identified by `tokenAddress`; `SELL` means selling it.
    #[serde(rename = "swapType")]
    pub swap_type: SolSwapQuickConfirmDetailSwapType,
    /// Mint address of the token exchanged in the swap.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
}

impl SolSwapQuickConfirmDetail {
    pub fn builder() -> SolSwapQuickConfirmDetailBuilder {
        <SolSwapQuickConfirmDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SolSwapQuickConfirmDetailBuilder {
    fee: Option<f64>,
    message_type: Option<SolSwapQuickConfirmDetailMessageType>,
    received: Option<f64>,
    slot_address: Option<String>,
    spent: Option<f64>,
    swap_type: Option<SolSwapQuickConfirmDetailSwapType>,
    token_address: Option<String>,
}

impl SolSwapQuickConfirmDetailBuilder {
    pub fn fee(mut self, value: f64) -> Self {
        self.fee = Some(value);
        self
    }

    pub fn message_type(mut self, value: SolSwapQuickConfirmDetailMessageType) -> Self {
        self.message_type = Some(value);
        self
    }

    pub fn received(mut self, value: f64) -> Self {
        self.received = Some(value);
        self
    }

    pub fn slot_address(mut self, value: impl Into<String>) -> Self {
        self.slot_address = Some(value.into());
        self
    }

    pub fn spent(mut self, value: f64) -> Self {
        self.spent = Some(value);
        self
    }

    pub fn swap_type(mut self, value: SolSwapQuickConfirmDetailSwapType) -> Self {
        self.swap_type = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SolSwapQuickConfirmDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fee`](SolSwapQuickConfirmDetailBuilder::fee)
    /// - [`message_type`](SolSwapQuickConfirmDetailBuilder::message_type)
    /// - [`received`](SolSwapQuickConfirmDetailBuilder::received)
    /// - [`slot_address`](SolSwapQuickConfirmDetailBuilder::slot_address)
    /// - [`spent`](SolSwapQuickConfirmDetailBuilder::spent)
    /// - [`swap_type`](SolSwapQuickConfirmDetailBuilder::swap_type)
    /// - [`token_address`](SolSwapQuickConfirmDetailBuilder::token_address)
    pub fn build(self) -> Result<SolSwapQuickConfirmDetail, BuildError> {
        Ok(SolSwapQuickConfirmDetail {
            fee: self.fee.ok_or_else(|| BuildError::missing_field("fee"))?,
            message_type: self
                .message_type
                .ok_or_else(|| BuildError::missing_field("message_type"))?,
            received: self
                .received
                .ok_or_else(|| BuildError::missing_field("received"))?,
            slot_address: self
                .slot_address
                .ok_or_else(|| BuildError::missing_field("slot_address"))?,
            spent: self
                .spent
                .ok_or_else(|| BuildError::missing_field("spent"))?,
            swap_type: self
                .swap_type
                .ok_or_else(|| BuildError::missing_field("swap_type"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
        })
    }
}
