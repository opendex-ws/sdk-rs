pub use crate::prelude::*;

/// Execution settings for buy and sell transactions, including gas, slippage, anti-MEV transport, and profit-taking or stop-loss targets.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeSettings {
    /// Whether to route transactions through an anti-MEV builder instead of the public mempool.
    #[serde(rename = "antiMev")]
    pub anti_mev: bool,
    /// Gas for buys. Use `AUTO`, `LOW`, `MEDIUM`, `HIGH`, or a priority fee in native tokens.
    #[serde(rename = "buyGas")]
    pub buy_gas: TradeSettingsBuyGas,
    /// Most the price may move on a buy. Use `AUTO` or a percentage. Defaults to 12.
    #[serde(rename = "buySlippagePct")]
    pub buy_slippage_pct: TradeSettingsBuySlippagePct,
    /// Gas for sells. Use `AUTO`, `LOW`, `MEDIUM`, `HIGH`, or a priority fee in native tokens.
    #[serde(rename = "sellGas")]
    pub sell_gas: TradeSettingsSellGas,
    /// Most the price may move on a sell. Use `AUTO` or a percentage. Defaults to 12.
    #[serde(rename = "sellSlippagePct")]
    pub sell_slippage_pct: TradeSettingsSellSlippagePct,
    /// Take-profit and stop-loss rules for the trade. An empty array means none.
    pub targets: Vec<TradeTargetConfig>,
}

impl TradeSettings {
    pub fn builder() -> TradeSettingsBuilder {
        <TradeSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeSettingsBuilder {
    anti_mev: Option<bool>,
    buy_gas: Option<TradeSettingsBuyGas>,
    buy_slippage_pct: Option<TradeSettingsBuySlippagePct>,
    sell_gas: Option<TradeSettingsSellGas>,
    sell_slippage_pct: Option<TradeSettingsSellSlippagePct>,
    targets: Option<Vec<TradeTargetConfig>>,
}

impl TradeSettingsBuilder {
    pub fn anti_mev(mut self, value: bool) -> Self {
        self.anti_mev = Some(value);
        self
    }

    pub fn buy_gas(mut self, value: TradeSettingsBuyGas) -> Self {
        self.buy_gas = Some(value);
        self
    }

    pub fn buy_slippage_pct(mut self, value: TradeSettingsBuySlippagePct) -> Self {
        self.buy_slippage_pct = Some(value);
        self
    }

    pub fn sell_gas(mut self, value: TradeSettingsSellGas) -> Self {
        self.sell_gas = Some(value);
        self
    }

    pub fn sell_slippage_pct(mut self, value: TradeSettingsSellSlippagePct) -> Self {
        self.sell_slippage_pct = Some(value);
        self
    }

    pub fn targets(mut self, value: Vec<TradeTargetConfig>) -> Self {
        self.targets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeSettings`].
    /// This method will fail if any of the following fields are not set:
    /// - [`anti_mev`](TradeSettingsBuilder::anti_mev)
    /// - [`buy_gas`](TradeSettingsBuilder::buy_gas)
    /// - [`buy_slippage_pct`](TradeSettingsBuilder::buy_slippage_pct)
    /// - [`sell_gas`](TradeSettingsBuilder::sell_gas)
    /// - [`sell_slippage_pct`](TradeSettingsBuilder::sell_slippage_pct)
    /// - [`targets`](TradeSettingsBuilder::targets)
    pub fn build(self) -> Result<TradeSettings, BuildError> {
        Ok(TradeSettings {
            anti_mev: self
                .anti_mev
                .ok_or_else(|| BuildError::missing_field("anti_mev"))?,
            buy_gas: self
                .buy_gas
                .ok_or_else(|| BuildError::missing_field("buy_gas"))?,
            buy_slippage_pct: self
                .buy_slippage_pct
                .ok_or_else(|| BuildError::missing_field("buy_slippage_pct"))?,
            sell_gas: self
                .sell_gas
                .ok_or_else(|| BuildError::missing_field("sell_gas"))?,
            sell_slippage_pct: self
                .sell_slippage_pct
                .ok_or_else(|| BuildError::missing_field("sell_slippage_pct"))?,
            targets: self
                .targets
                .ok_or_else(|| BuildError::missing_field("targets"))?,
        })
    }
}
