pub use crate::prelude::*;

/// Settings used for this buy. Omitted only when an inline buy supplied none and the defaults applied.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BuyExecutionDetailAppliedSettings {
    /// Whether buy and sell execution use builder transport instead of mempool transport. `true` selects builder transport; `false` selects mempool transport. Omitted only when `appliedSettings` is omitted; never `null`.
    #[serde(rename = "antiMev")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anti_mev: Option<bool>,
    /// Buy-side gas preference: `AUTO`, `LOW`, `MEDIUM`, or `HIGH`, or a non-negative custom priority fee in the chain's native-currency units; `0` is valid. A custom value sets the priority fee, not a total transaction-fee limit. Omitted only when `appliedSettings` is omitted; never `null`.
    #[serde(rename = "buyGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas: Option<GasSetting>,
    /// Buy-side slippage setting: `AUTO` for automatic handling, or a numeric percentage from 0 through 100 inclusive; `3` means 3%. Omitted only when `appliedSettings` is omitted; never `null`.
    #[serde(rename = "buySlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_slippage_pct: Option<SlippageSetting>,
    /// Gas preference for sell transactions associated with this trade: `AUTO`, `LOW`, `MEDIUM`, or `HIGH`, or a non-negative custom priority fee in the chain's native-currency units; `0` is valid. Omitted only when `appliedSettings` is omitted; never `null`. The setting is retained for subsequent sells.
    #[serde(rename = "sellGas")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas: Option<GasSetting>,
    /// Sell-side slippage setting for transactions associated with this trade: `AUTO` for automatic handling, or a numeric percentage from 0 through 100 inclusive; `3` means 3%. Omitted only when `appliedSettings` is omitted; never `null`.
    #[serde(rename = "sellSlippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_slippage_pct: Option<SlippageSetting>,
    /// Automatic-sell target configurations supplied for this buy. Entries use kind `TAKE_PROFIT` or `STOP_LOSS` and triggers `MULTIPLIER`, `PERCENT`, `PRICE`, or `MARKET_CAP_USD`. `sellPct` must be greater than 0 and at most 100%; take-profit multipliers must be greater than 1; stop-loss multipliers must be greater than 0 and less than 1. Stop-loss mode is `NORMAL` or `TRAILING` and defaults to `NORMAL` when omitted. This is a configuration list, not the live target list. When `appliedSettings` is present, the field is included and may be empty; otherwise it is omitted and never `null`. On DCA buys, existing live targets are preserved and matching submitted targets are not added.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<TradeTargetConfig>>,
}

impl BuyExecutionDetailAppliedSettings {
    pub fn builder() -> BuyExecutionDetailAppliedSettingsBuilder {
        <BuyExecutionDetailAppliedSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BuyExecutionDetailAppliedSettingsBuilder {
    anti_mev: Option<bool>,
    buy_gas: Option<GasSetting>,
    buy_slippage_pct: Option<SlippageSetting>,
    sell_gas: Option<GasSetting>,
    sell_slippage_pct: Option<SlippageSetting>,
    targets: Option<Vec<TradeTargetConfig>>,
}

impl BuyExecutionDetailAppliedSettingsBuilder {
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

    /// Consumes the builder and constructs a [`BuyExecutionDetailAppliedSettings`].
    pub fn build(self) -> Result<BuyExecutionDetailAppliedSettings, BuildError> {
        Ok(BuyExecutionDetailAppliedSettings {
            anti_mev: self.anti_mev,
            buy_gas: self.buy_gas,
            buy_slippage_pct: self.buy_slippage_pct,
            sell_gas: self.sell_gas,
            sell_slippage_pct: self.sell_slippage_pct,
            targets: self.targets,
        })
    }
}
