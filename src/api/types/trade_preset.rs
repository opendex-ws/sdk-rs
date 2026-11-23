pub use crate::prelude::*;

/// A saved buy preset containing a buy amount, buy strategy, and execution settings for preset-based buys. The preset’s execution settings are used instead of global or default trade settings.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradePreset {
    #[serde(flatten)]
    pub buy_core_fields: BuyCore,
    /// Gas, slippage, anti-MEV, and target settings used by buys with this preset. They replace the defaults outright rather than merging with them.
    pub settings: TradeSettings,
}

impl TradePreset {
    pub fn builder() -> TradePresetBuilder {
        <TradePresetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradePresetBuilder {
    buy_core_fields: Option<BuyCore>,
    settings: Option<TradeSettings>,
}

impl TradePresetBuilder {
    pub fn buy_core_fields(mut self, value: BuyCore) -> Self {
        self.buy_core_fields = Some(value);
        self
    }

    pub fn settings(mut self, value: TradeSettings) -> Self {
        self.settings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradePreset`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_core_fields`](TradePresetBuilder::buy_core_fields)
    /// - [`settings`](TradePresetBuilder::settings)
    pub fn build(self) -> Result<TradePreset, BuildError> {
        Ok(TradePreset {
            buy_core_fields: self
                .buy_core_fields
                .ok_or_else(|| BuildError::missing_field("buy_core_fields"))?,
            settings: self
                .settings
                .ok_or_else(|| BuildError::missing_field("settings"))?,
        })
    }
}
