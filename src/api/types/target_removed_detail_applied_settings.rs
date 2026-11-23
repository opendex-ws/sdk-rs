pub use crate::prelude::*;

/// Always an empty object. Removing a target does not change trade settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TargetRemovedDetailAppliedSettings {
    /// Whether anti-MEV protection was included in the settings change. `true` means enabled and `false` means disabled; when omitted, the removal event did not change this setting.
    #[serde(rename = "antiMev")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anti_mev: Option<bool>,
    /// Buy-side gas preference included in the settings change: `AUTO`, `LOW`, `MEDIUM`, `HIGH`, or a non-negative custom priority fee in the chain's native-currency units. When omitted, the removal event did not change buy gas.
    #[serde(rename = "buyGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas: Option<GasSetting>,
    /// Buy-side slippage setting included in the settings change: `AUTO` or a percentage from 0 through 100, where 1 means 1%. When omitted, the removal event did not change buy slippage.
    #[serde(rename = "buySlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_slippage_pct: Option<SlippageSetting>,
    /// Sell-side gas preference included in the settings change: `AUTO`, `LOW`, `MEDIUM`, `HIGH`, or a non-negative custom priority fee in the chain's native-currency units. When omitted, the removal event did not change sell gas.
    #[serde(rename = "sellGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas: Option<GasSetting>,
    /// Sell-side slippage setting included in the settings change: `AUTO` or a percentage from 0 through 100, where 1 means 1%. When omitted, the removal event did not change sell slippage.
    #[serde(rename = "sellSlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_slippage_pct: Option<SlippageSetting>,
    /// Replacement list of trade target configurations included in the settings change. When omitted, the removal event did not change the configured target list; this field does not return the removed target.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<TradeTargetConfig>>,
}

impl TargetRemovedDetailAppliedSettings {
    pub fn builder() -> TargetRemovedDetailAppliedSettingsBuilder {
        <TargetRemovedDetailAppliedSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TargetRemovedDetailAppliedSettingsBuilder {
    anti_mev: Option<bool>,
    buy_gas: Option<GasSetting>,
    buy_slippage_pct: Option<SlippageSetting>,
    sell_gas: Option<GasSetting>,
    sell_slippage_pct: Option<SlippageSetting>,
    targets: Option<Vec<TradeTargetConfig>>,
}

impl TargetRemovedDetailAppliedSettingsBuilder {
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

    /// Consumes the builder and constructs a [`TargetRemovedDetailAppliedSettings`].
    pub fn build(self) -> Result<TargetRemovedDetailAppliedSettings, BuildError> {
        Ok(TargetRemovedDetailAppliedSettings {
            anti_mev: self.anti_mev,
            buy_gas: self.buy_gas,
            buy_slippage_pct: self.buy_slippage_pct,
            sell_gas: self.sell_gas,
            sell_slippage_pct: self.sell_slippage_pct,
            targets: self.targets,
        })
    }
}
