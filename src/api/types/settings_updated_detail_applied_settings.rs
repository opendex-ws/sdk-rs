pub use crate::prelude::*;

/// Always an empty object. Read `trade.settings` for the resulting settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SettingsUpdatedDetailAppliedSettings {
    /// Whether anti-MEV protection is enabled in the settings applied by the server.
    #[serde(rename = "antiMev")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anti_mev: Option<bool>,
    /// Buy-transaction gas setting reported as changed by the update. It is `AUTO`, `LOW`, `MEDIUM`, or `HIGH`, or a non-negative custom priority fee in the chain’s native currency.
    #[serde(rename = "buyGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas: Option<GasSetting>,
    /// Buy-transaction slippage setting reported as changed by the update. It is `AUTO` or a percentage from 0 through 100, where `1` means 1%.
    #[serde(rename = "buySlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_slippage_pct: Option<SlippageSetting>,
    /// Sell-transaction gas setting reported as changed by the update. It is `AUTO`, `LOW`, `MEDIUM`, or `HIGH`, or a non-negative custom priority fee in the chain’s native currency.
    #[serde(rename = "sellGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas: Option<GasSetting>,
    /// Sell-transaction slippage setting reported as changed by the update. It is `AUTO` or a percentage from 0 through 100, where `1` means 1%.
    #[serde(rename = "sellSlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_slippage_pct: Option<SlippageSetting>,
    /// Trade target configurations reported as changed by the update. Each item defines a take-profit or stop-loss target; an included empty array clears the configured targets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<TradeTargetConfig>>,
}

impl SettingsUpdatedDetailAppliedSettings {
    pub fn builder() -> SettingsUpdatedDetailAppliedSettingsBuilder {
        <SettingsUpdatedDetailAppliedSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SettingsUpdatedDetailAppliedSettingsBuilder {
    anti_mev: Option<bool>,
    buy_gas: Option<GasSetting>,
    buy_slippage_pct: Option<SlippageSetting>,
    sell_gas: Option<GasSetting>,
    sell_slippage_pct: Option<SlippageSetting>,
    targets: Option<Vec<TradeTargetConfig>>,
}

impl SettingsUpdatedDetailAppliedSettingsBuilder {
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

    /// Consumes the builder and constructs a [`SettingsUpdatedDetailAppliedSettings`].
    pub fn build(self) -> Result<SettingsUpdatedDetailAppliedSettings, BuildError> {
        Ok(SettingsUpdatedDetailAppliedSettings {
            anti_mev: self.anti_mev,
            buy_gas: self.buy_gas,
            buy_slippage_pct: self.buy_slippage_pct,
            sell_gas: self.sell_gas,
            sell_slippage_pct: self.sell_slippage_pct,
            targets: self.targets,
        })
    }
}
