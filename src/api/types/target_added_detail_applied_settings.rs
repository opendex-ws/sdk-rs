pub use crate::prelude::*;

/// Always an empty object. Adding a target does not change trade settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TargetAddedDetailAppliedSettings {
    /// Whether transactions use anti-MEV builder routing (`true`) or public-mempool routing (`false`). Omitted, rather than set to `null`, when no applied value is reported; this field is omitted from target-added details.
    #[serde(rename = "antiMev")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anti_mev: Option<bool>,
    /// Buy-side gas setting in the applied-settings diff. It is omitted from target-added events because adding a target does not change buy gas. When present, it is `AUTO`, `LOW`, `MEDIUM`, `HIGH`, or a non-negative custom priority fee in the chain’s native currency.
    #[serde(rename = "buyGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas: Option<GasSetting>,
    /// Buy-side slippage setting in the applied-settings diff. When present, it is `AUTO` for adaptive slippage or a numeric percentage, where `1` means 1%, from 0% through 100% and representable to 0.001 percentage points. It is omitted from `ADD_TARGET` details because no settings are applied; omission does not indicate a default value.
    #[serde(rename = "buySlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_slippage_pct: Option<SlippageSetting>,
    /// Sell-side gas setting in the applied-settings diff. When present, it is `AUTO`, `LOW`, `MEDIUM`, `HIGH`, or a non-negative custom priority-fee budget in native-token decimal units. It is omitted when the action does not change sell gas; adding a target omits it.
    #[serde(rename = "sellGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas: Option<GasSetting>,
    /// Sell-side slippage setting in the applied-settings diff: `AUTO` or a numeric percentage from 0 through 100 inclusive, where `12` means 12%. It is omitted when no sell-slippage setting is reported; adding a target does not change this setting, so `ADD_TARGET` details omit it. Omission does not imply a new default; use the trade’s current settings when needed.
    #[serde(rename = "sellSlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_slippage_pct: Option<SlippageSetting>,
    /// The configured target list reported in the applied-settings diff, not the live target records. When present, an empty array means there are no target configurations; the field is omitted when target settings were not changed or reported. In `ADD_TARGET` details, the newly added live target is returned separately in `target`, so this field is omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<TradeTargetConfig>>,
}

impl TargetAddedDetailAppliedSettings {
    pub fn builder() -> TargetAddedDetailAppliedSettingsBuilder {
        <TargetAddedDetailAppliedSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TargetAddedDetailAppliedSettingsBuilder {
    anti_mev: Option<bool>,
    buy_gas: Option<GasSetting>,
    buy_slippage_pct: Option<SlippageSetting>,
    sell_gas: Option<GasSetting>,
    sell_slippage_pct: Option<SlippageSetting>,
    targets: Option<Vec<TradeTargetConfig>>,
}

impl TargetAddedDetailAppliedSettingsBuilder {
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

    /// Consumes the builder and constructs a [`TargetAddedDetailAppliedSettings`].
    pub fn build(self) -> Result<TargetAddedDetailAppliedSettings, BuildError> {
        Ok(TargetAddedDetailAppliedSettings {
            anti_mev: self.anti_mev,
            buy_gas: self.buy_gas,
            buy_slippage_pct: self.buy_slippage_pct,
            sell_gas: self.sell_gas,
            sell_slippage_pct: self.sell_slippage_pct,
            targets: self.targets,
        })
    }
}
