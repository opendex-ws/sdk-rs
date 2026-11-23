pub use crate::prelude::*;

/// A current trade with status `PENDING` or `ACTIVE`, including its execution settings, live sell targets, pending swaps, and current token price, market capitalization, and remaining-position value in USD and the chain’s native or quote-token currency.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActiveTrade {
    #[serde(flatten)]
    pub trade_base_fields: TradeBase,
    /// Targets that can still trigger. Triggered ones move to `metTargets`.
    #[serde(rename = "activeTargets")]
    pub active_targets: Vec<TradeTarget>,
    /// Current market capitalization of the token.
    #[serde(rename = "currentMcap")]
    pub current_mcap: ActiveTradeCurrentMcap,
    /// Current price of one token.
    #[serde(rename = "currentPrice")]
    pub current_price: ActiveTradeCurrentPrice,
    /// Current value of the tokens still held.
    #[serde(rename = "currentValue")]
    pub current_value: ActiveTradeCurrentValue,
    /// Swaps waiting to be sent or already in flight. Failed swaps are dropped.
    #[serde(rename = "pendingSwaps")]
    pub pending_swaps: Vec<ActiveTradePendingSwapsItem>,
    /// Gas, slippage, anti-MEV, and target settings in force for the trade.
    pub settings: TradeSettings,
    /// `PENDING` until the first buy confirms; `ACTIVE` once the trade holds tokens.
    pub status: ActiveTradeStatus,
}

impl ActiveTrade {
    pub fn builder() -> ActiveTradeBuilder {
        <ActiveTradeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ActiveTradeBuilder {
    trade_base_fields: Option<TradeBase>,
    active_targets: Option<Vec<TradeTarget>>,
    current_mcap: Option<ActiveTradeCurrentMcap>,
    current_price: Option<ActiveTradeCurrentPrice>,
    current_value: Option<ActiveTradeCurrentValue>,
    pending_swaps: Option<Vec<ActiveTradePendingSwapsItem>>,
    settings: Option<TradeSettings>,
    status: Option<ActiveTradeStatus>,
}

impl ActiveTradeBuilder {
    pub fn trade_base_fields(mut self, value: TradeBase) -> Self {
        self.trade_base_fields = Some(value);
        self
    }

    pub fn active_targets(mut self, value: Vec<TradeTarget>) -> Self {
        self.active_targets = Some(value);
        self
    }

    pub fn current_mcap(mut self, value: ActiveTradeCurrentMcap) -> Self {
        self.current_mcap = Some(value);
        self
    }

    pub fn current_price(mut self, value: ActiveTradeCurrentPrice) -> Self {
        self.current_price = Some(value);
        self
    }

    pub fn current_value(mut self, value: ActiveTradeCurrentValue) -> Self {
        self.current_value = Some(value);
        self
    }

    pub fn pending_swaps(mut self, value: Vec<ActiveTradePendingSwapsItem>) -> Self {
        self.pending_swaps = Some(value);
        self
    }

    pub fn settings(mut self, value: TradeSettings) -> Self {
        self.settings = Some(value);
        self
    }

    pub fn status(mut self, value: ActiveTradeStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ActiveTrade`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_base_fields`](ActiveTradeBuilder::trade_base_fields)
    /// - [`active_targets`](ActiveTradeBuilder::active_targets)
    /// - [`current_mcap`](ActiveTradeBuilder::current_mcap)
    /// - [`current_price`](ActiveTradeBuilder::current_price)
    /// - [`current_value`](ActiveTradeBuilder::current_value)
    /// - [`pending_swaps`](ActiveTradeBuilder::pending_swaps)
    /// - [`settings`](ActiveTradeBuilder::settings)
    /// - [`status`](ActiveTradeBuilder::status)
    pub fn build(self) -> Result<ActiveTrade, BuildError> {
        Ok(ActiveTrade {
            trade_base_fields: self
                .trade_base_fields
                .ok_or_else(|| BuildError::missing_field("trade_base_fields"))?,
            active_targets: self
                .active_targets
                .ok_or_else(|| BuildError::missing_field("active_targets"))?,
            current_mcap: self
                .current_mcap
                .ok_or_else(|| BuildError::missing_field("current_mcap"))?,
            current_price: self
                .current_price
                .ok_or_else(|| BuildError::missing_field("current_price"))?,
            current_value: self
                .current_value
                .ok_or_else(|| BuildError::missing_field("current_value"))?,
            pending_swaps: self
                .pending_swaps
                .ok_or_else(|| BuildError::missing_field("pending_swaps"))?,
            settings: self
                .settings
                .ok_or_else(|| BuildError::missing_field("settings"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
