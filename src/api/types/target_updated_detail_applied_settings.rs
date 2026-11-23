pub use crate::prelude::*;

/// Always an empty object. Updating a target does not change trade settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TargetUpdatedDetailAppliedSettings {
    /// Whether anti-MEV transaction routing is enabled in the settings diff. A present `false` disables it; omission means the diff contains no anti-MEV entry. Target updates currently publish an empty diff, so this property is omitted for this action.
    #[serde(rename = "antiMev")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anti_mev: Option<bool>,
    /// Buy-side gas setting in the settings diff. Values are `AUTO`, `LOW`, `MEDIUM`, `HIGH`, or a custom non-negative priority-fee budget in native-token units; omission means it was unchanged.
    #[serde(rename = "buyGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas: Option<GasSetting>,
    /// Buy-side slippage setting in the settings diff. `AUTO` selects adaptive slippage; a numeric value is a percentage from 0 through 100 (`1` means 1%); omission means it was unchanged.
    #[serde(rename = "buySlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_slippage_pct: Option<SlippageSetting>,
    /// Sell-side gas setting in the settings diff. Values are `AUTO`, `LOW`, `MEDIUM`, `HIGH`, or a custom non-negative priority-fee budget in native-token units; omission means it was unchanged.
    #[serde(rename = "sellGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas: Option<GasSetting>,
    /// Sell-side slippage setting in the settings diff. `AUTO` selects adaptive slippage; a numeric value is a percentage from 0 through 100 (`1` means 1%); omission means it was unchanged.
    #[serde(rename = "sellSlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_slippage_pct: Option<SlippageSetting>,
    /// Configured sell-target rules in the partial settings diff. This is a list of `TradeTargetConfig` entries, not live target state; omission means the diff contains no target-list entry. Target updates currently publish an empty diff, so this property is omitted for this action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<TradeTargetConfig>>,
}

impl TargetUpdatedDetailAppliedSettings {
    pub fn builder() -> TargetUpdatedDetailAppliedSettingsBuilder {
        <TargetUpdatedDetailAppliedSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TargetUpdatedDetailAppliedSettingsBuilder {
    anti_mev: Option<bool>,
    buy_gas: Option<GasSetting>,
    buy_slippage_pct: Option<SlippageSetting>,
    sell_gas: Option<GasSetting>,
    sell_slippage_pct: Option<SlippageSetting>,
    targets: Option<Vec<TradeTargetConfig>>,
}

impl TargetUpdatedDetailAppliedSettingsBuilder {
    pub fn anti_mev(mut self, value: bool) -> Self {
        self.anti_mev = Some(value);
        self
    }

    pub fn buy_gas(mut self, value: GasSetting) -> Self {
        self.buy_gas = Some(value);
        self
    }

    pub fn buy_slippage_pct(mut self, value: SlippageSetting) -> Self {
        self.buy_slippage_pct = Some(value);
        self
    }

    pub fn sell_gas(mut self, value: GasSetting) -> Self {
        self.sell_gas = Some(value);
        self
    }

    pub fn sell_slippage_pct(mut self, value: SlippageSetting) -> Self {
        self.sell_slippage_pct = Some(value);
        self
    }

    pub fn targets(mut self, value: Vec<TradeTargetConfig>) -> Self {
        self.targets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TargetUpdatedDetailAppliedSettings`].
    pub fn build(self) -> Result<TargetUpdatedDetailAppliedSettings, BuildError> {
        Ok(TargetUpdatedDetailAppliedSettings {
            anti_mev: self.anti_mev,
            buy_gas: self.buy_gas,
            buy_slippage_pct: self.buy_slippage_pct,
            sell_gas: self.sell_gas,
            sell_slippage_pct: self.sell_slippage_pct,
            targets: self.targets,
        })
    }
}
