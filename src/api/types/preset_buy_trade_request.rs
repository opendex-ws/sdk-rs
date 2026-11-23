pub use crate::prelude::*;

/// Request body for buying the route's token with a saved trade preset. The selected preset supplies omitted buy values and settings; `amount` and `strategy` can override its values.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PresetBuyTradeRequest {
    #[serde(flatten)]
    pub buy_core_partial_fields: BuyCorePartial,
    /// Pair to trade on. Omit it and the server picks the best pair for the token.
    #[serde(rename = "pairAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pair_address: Option<Address>,
    /// Preset slot to buy with. The slot must already be configured.
    pub preset: TradePresetSlot,
}

impl PresetBuyTradeRequest {
    pub fn builder() -> PresetBuyTradeRequestBuilder {
        <PresetBuyTradeRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PresetBuyTradeRequestBuilder {
    buy_core_partial_fields: Option<BuyCorePartial>,
    pair_address: Option<Address>,
    preset: Option<TradePresetSlot>,
}

impl PresetBuyTradeRequestBuilder {
    pub fn buy_core_partial_fields(mut self, value: BuyCorePartial) -> Self {
        self.buy_core_partial_fields = Some(value);
        self
    }

    pub fn pair_address(mut self, value: Address) -> Self {
        self.pair_address = Some(value);
        self
    }

    pub fn preset(mut self, value: TradePresetSlot) -> Self {
        self.preset = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PresetBuyTradeRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_core_partial_fields`](PresetBuyTradeRequestBuilder::buy_core_partial_fields)
    /// - [`preset`](PresetBuyTradeRequestBuilder::preset)
    pub fn build(self) -> Result<PresetBuyTradeRequest, BuildError> {
        Ok(PresetBuyTradeRequest {
            buy_core_partial_fields: self
                .buy_core_partial_fields
                .ok_or_else(|| BuildError::missing_field("buy_core_partial_fields"))?,
            pair_address: self.pair_address,
            preset: self
                .preset
                .ok_or_else(|| BuildError::missing_field("preset"))?,
        })
    }
}
