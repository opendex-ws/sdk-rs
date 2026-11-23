pub use crate::prelude::*;

/// Always omitted. Read `trade.settings` for the resulting settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSettingsDetailAppliedSettings {
    /// Changed anti-MEV setting: `true` enables anti-MEV protection and `false` disables it. Omission means this setting was not changed; it does not indicate a default.
    #[serde(rename = "antiMev")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anti_mev: Option<bool>,
    /// Changed gas setting for buy transactions: `AUTO`, `LOW`, `MEDIUM`, `HIGH`, or a non-negative number representing the native-token priority-fee/tip budget. Omission means buy gas was not changed.
    #[serde(rename = "buyGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas: Option<GasSetting>,
    /// Changed buy slippage tolerance. Use `AUTO` for adaptive slippage or a number from 0 through 100 in percent units (`1` means 1%). Omission means buy slippage was not changed.
    #[serde(rename = "buySlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_slippage_pct: Option<SlippageSetting>,
    /// Changed gas setting for sell transactions: `AUTO`, `LOW`, `MEDIUM`, `HIGH`, or a non-negative number representing the native-token priority-fee/tip budget. Omission means sell gas was not changed.
    #[serde(rename = "sellGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas: Option<GasSetting>,
    /// Changed sell slippage tolerance. Use `AUTO` for adaptive slippage or a number from 0 through 100 in percent units (`1` means 1%). Omission means sell slippage was not changed.
    #[serde(rename = "sellSlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_slippage_pct: Option<SlippageSetting>,
    /// Changed configured trade-target list. When present, this is the new list of `TradeTargetConfig` entries; an empty list removes all configured targets, while omission means targets were not changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<TradeTargetConfig>>,
}

impl UpdateSettingsDetailAppliedSettings {
    pub fn builder() -> UpdateSettingsDetailAppliedSettingsBuilder {
        <UpdateSettingsDetailAppliedSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSettingsDetailAppliedSettingsBuilder {
    anti_mev: Option<bool>,
    buy_gas: Option<GasSetting>,
    buy_slippage_pct: Option<SlippageSetting>,
    sell_gas: Option<GasSetting>,
    sell_slippage_pct: Option<SlippageSetting>,
    targets: Option<Vec<TradeTargetConfig>>,
}

impl UpdateSettingsDetailAppliedSettingsBuilder {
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

    /// Consumes the builder and constructs a [`UpdateSettingsDetailAppliedSettings`].
    pub fn build(self) -> Result<UpdateSettingsDetailAppliedSettings, BuildError> {
        Ok(UpdateSettingsDetailAppliedSettings {
            anti_mev: self.anti_mev,
            buy_gas: self.buy_gas,
            buy_slippage_pct: self.buy_slippage_pct,
            sell_gas: self.sell_gas,
            sell_slippage_pct: self.sell_slippage_pct,
            targets: self.targets,
        })
    }
}
