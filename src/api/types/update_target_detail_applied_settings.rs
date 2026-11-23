pub use crate::prelude::*;

/// Always omitted. Updating a target does not change trade settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateTargetDetailAppliedSettings {
    /// Whether anti-MEV transaction routing is enabled in the reported effective trade settings. `true` enables anti-MEV builder routing, and `false` uses mempool routing. The field is omitted when no settings diff is returned, including update-target responses because updating a target does not change trade settings.
    #[serde(rename = "antiMev")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anti_mev: Option<bool>,
    /// Buy-side gas setting in the effective trade-settings diff: `AUTO`, `LOW`, `MEDIUM`, `HIGH`, or a non-negative custom native-token priority fee. This field is omitted when no buy-gas setting is present; `appliedSettings` is omitted because updating a target does not apply trade settings.
    #[serde(rename = "buyGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas: Option<GasSetting>,
    /// Buy-side slippage setting: `AUTO` or a numeric percentage from 0% through 100%, in increments of 0.001 percentage point. This field is omitted from update-target responses because `appliedSettings` is omitted.
    #[serde(rename = "buySlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_slippage_pct: Option<SlippageSetting>,
    /// When included in `appliedSettings`, the sell-side gas setting is `AUTO`, `LOW`, `MEDIUM`, or `HIGH`, or a non-negative priority fee in the chain’s native token with up to 12 decimal places, including `0`. In update-target responses, `appliedSettings` is omitted; omission of `sellGas` in a returned settings object means no sell-gas value is supplied.
    #[serde(rename = "sellGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas: Option<GasSetting>,
    /// Effective sell-trade slippage setting. It is `"AUTO"` for automatic slippage or a non-negative percentage from 0 to 100, where `1` means 1%. The field is omitted when no effective settings are returned, including for target-only updates.
    #[serde(rename = "sellSlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_slippage_pct: Option<SlippageSetting>,
    /// Sell-target configurations in the applied-settings diff, not live targets with IDs or statuses. Omitted or `null` means no target-setting change; an empty array clears all configured sell targets. This update-target response currently omits `appliedSettings`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<TradeTargetConfig>>,
}

impl UpdateTargetDetailAppliedSettings {
    pub fn builder() -> UpdateTargetDetailAppliedSettingsBuilder {
        <UpdateTargetDetailAppliedSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTargetDetailAppliedSettingsBuilder {
    anti_mev: Option<bool>,
    buy_gas: Option<GasSetting>,
    buy_slippage_pct: Option<SlippageSetting>,
    sell_gas: Option<GasSetting>,
    sell_slippage_pct: Option<SlippageSetting>,
    targets: Option<Vec<TradeTargetConfig>>,
}

impl UpdateTargetDetailAppliedSettingsBuilder {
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

    /// Consumes the builder and constructs a [`UpdateTargetDetailAppliedSettings`].
    pub fn build(self) -> Result<UpdateTargetDetailAppliedSettings, BuildError> {
        Ok(UpdateTargetDetailAppliedSettings {
            anti_mev: self.anti_mev,
            buy_gas: self.buy_gas,
            buy_slippage_pct: self.buy_slippage_pct,
            sell_gas: self.sell_gas,
            sell_slippage_pct: self.sell_slippage_pct,
            targets: self.targets,
        })
    }
}
