pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WsSolSwapQuickConfirm {
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub fee: f64,
    #[serde(rename = "messageType")]
    #[serde(default)]
    pub message_type: String,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub received: f64,
    #[serde(rename = "slotAddress")]
    #[serde(default)]
    pub slot_address: String,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub spent: f64,
    #[serde(rename = "swapType")]
    #[serde(default)]
    pub swap_type: String,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: String,
}

impl WsSolSwapQuickConfirm {
    pub fn builder() -> WsSolSwapQuickConfirmBuilder {
        <WsSolSwapQuickConfirmBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSolSwapQuickConfirmBuilder {
    fee: Option<f64>,
    message_type: Option<String>,
    received: Option<f64>,
    slot_address: Option<String>,
    spent: Option<f64>,
    swap_type: Option<String>,
    token_address: Option<String>,
}

impl WsSolSwapQuickConfirmBuilder {
    pub fn fee(mut self, value: f64) -> Self {
        self.fee = Some(value);
        self
    }

    pub fn message_type(mut self, value: impl Into<String>) -> Self {
        self.message_type = Some(value.into());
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

    pub fn swap_type(mut self, value: impl Into<String>) -> Self {
        self.swap_type = Some(value.into());
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsSolSwapQuickConfirm`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fee`](WsSolSwapQuickConfirmBuilder::fee)
    /// - [`message_type`](WsSolSwapQuickConfirmBuilder::message_type)
    /// - [`received`](WsSolSwapQuickConfirmBuilder::received)
    /// - [`slot_address`](WsSolSwapQuickConfirmBuilder::slot_address)
    /// - [`spent`](WsSolSwapQuickConfirmBuilder::spent)
    /// - [`swap_type`](WsSolSwapQuickConfirmBuilder::swap_type)
    /// - [`token_address`](WsSolSwapQuickConfirmBuilder::token_address)
    pub fn build(self) -> Result<WsSolSwapQuickConfirm, BuildError> {
        Ok(WsSolSwapQuickConfirm {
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
