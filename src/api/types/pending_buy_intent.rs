pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PendingBuyIntent {
    #[serde(flatten)]
    pub pending_buy_core_fields: PendingBuyCore,
    /// address. Format depends on chain: base58 for Solana, hex 0x-prefixed for EVM chains.
    #[serde(rename = "pairAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pair_address: Option<String>,
}

impl PendingBuyIntent {
    pub fn builder() -> PendingBuyIntentBuilder {
        <PendingBuyIntentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PendingBuyIntentBuilder {
    pending_buy_core_fields: Option<PendingBuyCore>,
    pair_address: Option<String>,
}

impl PendingBuyIntentBuilder {
    pub fn pending_buy_core_fields(mut self, value: PendingBuyCore) -> Self {
        self.pending_buy_core_fields = Some(value);
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PendingBuyIntent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pending_buy_core_fields`](PendingBuyIntentBuilder::pending_buy_core_fields)
    pub fn build(self) -> Result<PendingBuyIntent, BuildError> {
        Ok(PendingBuyIntent {
            pending_buy_core_fields: self
                .pending_buy_core_fields
                .ok_or_else(|| BuildError::missing_field("pending_buy_core_fields"))?,
            pair_address: self.pair_address,
        })
    }
}
