pub use crate::prelude::*;

/// Always omitted. Removing a target does not change trade settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RemoveTargetDetailAppliedSettings {
    /// Whether anti-MEV protection is enabled in the applied settings.
    #[serde(rename = "antiMev")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anti_mev: Option<bool>,
    /// Buy-side gas setting: `AUTO`, `LOW`, `MEDIUM`, or `HIGH`, or a non-negative custom priority fee in the chain’s native currency. Omitted when buy-gas settings were not changed or reported.
    #[serde(rename = "buyGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas: Option<GasSetting>,
    /// Buy-side slippage setting: `AUTO` or a non-negative percentage in percentage points (`3` means 3%). Omitted when buy slippage was not changed or reported.
    #[serde(rename = "buySlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_slippage_pct: Option<SlippageSetting>,
    /// Sell-side gas setting: `AUTO`, `LOW`, `MEDIUM`, or `HIGH`, or a non-negative custom priority fee in the chain’s native currency. Omitted when sell-gas settings were not changed or reported.
    #[serde(rename = "sellGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas: Option<GasSetting>,
    /// Sell-side slippage setting: `AUTO` or a non-negative percentage in percentage points (`3` means 3%). Omitted when sell slippage was not changed or reported.
    #[serde(rename = "sellSlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_slippage_pct: Option<SlippageSetting>,
    /// Trade-target configurations remaining in the applied settings diff. Entries are `TAKE_PROFIT` or `STOP_LOSS` configurations, not live targets with IDs or statuses. An empty array means no targets are configured; the member is omitted when target settings are not reported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<TradeTargetConfig>>,
}

impl RemoveTargetDetailAppliedSettings {
    pub fn builder() -> RemoveTargetDetailAppliedSettingsBuilder {
        <RemoveTargetDetailAppliedSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RemoveTargetDetailAppliedSettingsBuilder {
    anti_mev: Option<bool>,
    buy_gas: Option<GasSetting>,
    buy_slippage_pct: Option<SlippageSetting>,
    sell_gas: Option<GasSetting>,
    sell_slippage_pct: Option<SlippageSetting>,
    targets: Option<Vec<TradeTargetConfig>>,
}

impl RemoveTargetDetailAppliedSettingsBuilder {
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

    /// Consumes the builder and constructs a [`RemoveTargetDetailAppliedSettings`].
    pub fn build(self) -> Result<RemoveTargetDetailAppliedSettings, BuildError> {
        Ok(RemoveTargetDetailAppliedSettings {
            anti_mev: self.anti_mev,
            buy_gas: self.buy_gas,
            buy_slippage_pct: self.buy_slippage_pct,
            sell_gas: self.sell_gas,
            sell_slippage_pct: self.sell_slippage_pct,
            targets: self.targets,
        })
    }
}
