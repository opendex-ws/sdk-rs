pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotChainConfigDiffTrade {
    /// Whether anti-MEV transaction routing is enabled for bot trades. For an existing chain, omit it or set it to `null` to preserve the current value; set it to `true` or `false` to replace it. A new chain requires a non-`null` boolean.
    #[serde(rename = "antiMev")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anti_mev: Option<bool>,
    /// Buy-side gas setting: `AUTO`, `LOW`, `MEDIUM`, `HIGH`, or a non-negative custom priority-fee amount in the chain's native currency. For an existing chain, omit it or set it to `null` to preserve the current value; a new chain requires a non-`null` setting.
    #[serde(rename = "buyGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas: Option<GasSetting>,
    /// Buy-side slippage setting. Use `AUTO` for adaptive slippage or a percentage from 0 through 100 inclusive, where `1` means 1%. For an existing chain, omit it or set it to `null` to preserve the current value; a new chain requires a non-`null` setting.
    #[serde(rename = "buySlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_slippage_pct: Option<SlippageSetting>,
    /// Sell-side gas setting: `AUTO`, `LOW`, `MEDIUM`, `HIGH`, or a non-negative custom priority-fee amount in the chain's native currency. For an existing chain, omit it or set it to `null` to preserve the current value; a new chain requires a non-`null` setting.
    #[serde(rename = "sellGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas: Option<GasSetting>,
    /// Sell-side slippage setting. Use `AUTO` for adaptive slippage or a percentage from 0 through 100 inclusive, where `1` means 1%. For an existing chain, omit it or set it to `null` to preserve the current value; a new chain requires a non-`null` setting.
    #[serde(rename = "sellSlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_slippage_pct: Option<SlippageSetting>,
    /// Replaces every target on the chain. Send `[]` to clear them all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<TradeTargetConfig>>,
}

impl BotChainConfigDiffTrade {
    pub fn builder() -> BotChainConfigDiffTradeBuilder {
        <BotChainConfigDiffTradeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotChainConfigDiffTradeBuilder {
    anti_mev: Option<bool>,
    buy_gas: Option<GasSetting>,
    buy_slippage_pct: Option<SlippageSetting>,
    sell_gas: Option<GasSetting>,
    sell_slippage_pct: Option<SlippageSetting>,
    targets: Option<Vec<TradeTargetConfig>>,
}

impl BotChainConfigDiffTradeBuilder {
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

    /// Consumes the builder and constructs a [`BotChainConfigDiffTrade`].
    pub fn build(self) -> Result<BotChainConfigDiffTrade, BuildError> {
        Ok(BotChainConfigDiffTrade {
            anti_mev: self.anti_mev,
            buy_gas: self.buy_gas,
            buy_slippage_pct: self.buy_slippage_pct,
            sell_gas: self.sell_gas,
            sell_slippage_pct: self.sell_slippage_pct,
            targets: self.targets,
        })
    }
}
