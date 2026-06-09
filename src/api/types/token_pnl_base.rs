pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenPnlBase {
    #[serde(rename = "avgCostBought")]
    #[serde(default)]
    pub avg_cost_bought: StringEncodedDecimal,
    #[serde(rename = "avgCostSold")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_cost_sold: Option<StringEncodedDecimal>,
    #[serde(rename = "balanceUsd")]
    #[serde(default)]
    pub balance_usd: StringEncodedDecimal,
    #[serde(rename = "boughtUsd")]
    #[serde(default)]
    pub bought_usd: StringEncodedDecimal,
    #[serde(default)]
    pub buys: i64,
    #[serde(rename = "currentPrice")]
    #[serde(default)]
    pub current_price: StringEncodedDecimal,
    #[serde(rename = "holdingDurationSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holding_duration_seconds: Option<i64>,
    #[serde(rename = "marketCap")]
    #[serde(default)]
    pub market_cap: StringEncodedDecimal,
    #[serde(rename = "pnlVolumeRatio")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pnl_volume_ratio: Option<StringEncodedDecimal>,
    #[serde(rename = "positionPct")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub position_pct: f64,
    #[serde(default)]
    pub profit: StringEncodedDecimal,
    #[serde(rename = "profitPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profit_pct: Option<StringEncodedDecimal>,
    #[serde(rename = "remainingTokens")]
    #[serde(default)]
    pub remaining_tokens: StringEncodedDecimal,
    #[serde(default)]
    pub sells: i64,
    #[serde(rename = "soldUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sold_usd: Option<StringEncodedDecimal>,
    #[serde(default)]
    pub token: String,
    #[serde(rename = "totalFees")]
    #[serde(default)]
    pub total_fees: StringEncodedDecimal,
    #[serde(rename = "totalTokens")]
    #[serde(default)]
    pub total_tokens: StringEncodedDecimal,
    #[serde(rename = "totalTradingDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_trading_days: Option<i64>,
    #[serde(rename = "totalVolume")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_volume: Option<StringEncodedDecimal>,
    #[serde(rename = "unrealizedProfitPct")]
    #[serde(default)]
    pub unrealized_profit_pct: StringEncodedDecimal,
    #[serde(rename = "unrealizedProfitUsd")]
    #[serde(default)]
    pub unrealized_profit_usd: StringEncodedDecimal,
}

impl TokenPnlBase {
    pub fn builder() -> TokenPnlBaseBuilder {
        <TokenPnlBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenPnlBaseBuilder {
    avg_cost_bought: Option<StringEncodedDecimal>,
    avg_cost_sold: Option<StringEncodedDecimal>,
    balance_usd: Option<StringEncodedDecimal>,
    bought_usd: Option<StringEncodedDecimal>,
    buys: Option<i64>,
    current_price: Option<StringEncodedDecimal>,
    holding_duration_seconds: Option<i64>,
    market_cap: Option<StringEncodedDecimal>,
    pnl_volume_ratio: Option<StringEncodedDecimal>,
    position_pct: Option<f64>,
    profit: Option<StringEncodedDecimal>,
    profit_pct: Option<StringEncodedDecimal>,
    remaining_tokens: Option<StringEncodedDecimal>,
    sells: Option<i64>,
    sold_usd: Option<StringEncodedDecimal>,
    token: Option<String>,
    total_fees: Option<StringEncodedDecimal>,
    total_tokens: Option<StringEncodedDecimal>,
    total_trading_days: Option<i64>,
    total_volume: Option<StringEncodedDecimal>,
    unrealized_profit_pct: Option<StringEncodedDecimal>,
    unrealized_profit_usd: Option<StringEncodedDecimal>,
}

impl TokenPnlBaseBuilder {
    pub fn avg_cost_bought(mut self, value: StringEncodedDecimal) -> Self {
        self.avg_cost_bought = Some(value);
        self
    }

    pub fn avg_cost_sold(mut self, value: StringEncodedDecimal) -> Self {
        self.avg_cost_sold = Some(value);
        self
    }

    pub fn balance_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.balance_usd = Some(value);
        self
    }

    pub fn bought_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.bought_usd = Some(value);
        self
    }

    pub fn buys(mut self, value: i64) -> Self {
        self.buys = Some(value);
        self
    }

    pub fn current_price(mut self, value: StringEncodedDecimal) -> Self {
        self.current_price = Some(value);
        self
    }

    pub fn holding_duration_seconds(mut self, value: i64) -> Self {
        self.holding_duration_seconds = Some(value);
        self
    }

    pub fn market_cap(mut self, value: StringEncodedDecimal) -> Self {
        self.market_cap = Some(value);
        self
    }

    pub fn pnl_volume_ratio(mut self, value: StringEncodedDecimal) -> Self {
        self.pnl_volume_ratio = Some(value);
        self
    }

    pub fn position_pct(mut self, value: f64) -> Self {
        self.position_pct = Some(value);
        self
    }

    pub fn profit(mut self, value: StringEncodedDecimal) -> Self {
        self.profit = Some(value);
        self
    }

    pub fn profit_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.profit_pct = Some(value);
        self
    }

    pub fn remaining_tokens(mut self, value: StringEncodedDecimal) -> Self {
        self.remaining_tokens = Some(value);
        self
    }

    pub fn sells(mut self, value: i64) -> Self {
        self.sells = Some(value);
        self
    }

    pub fn sold_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.sold_usd = Some(value);
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    pub fn total_fees(mut self, value: StringEncodedDecimal) -> Self {
        self.total_fees = Some(value);
        self
    }

    pub fn total_tokens(mut self, value: StringEncodedDecimal) -> Self {
        self.total_tokens = Some(value);
        self
    }

    pub fn total_trading_days(mut self, value: i64) -> Self {
        self.total_trading_days = Some(value);
        self
    }

    pub fn total_volume(mut self, value: StringEncodedDecimal) -> Self {
        self.total_volume = Some(value);
        self
    }

    pub fn unrealized_profit_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.unrealized_profit_pct = Some(value);
        self
    }

    pub fn unrealized_profit_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.unrealized_profit_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenPnlBase`].
    /// This method will fail if any of the following fields are not set:
    /// - [`avg_cost_bought`](TokenPnlBaseBuilder::avg_cost_bought)
    /// - [`balance_usd`](TokenPnlBaseBuilder::balance_usd)
    /// - [`bought_usd`](TokenPnlBaseBuilder::bought_usd)
    /// - [`buys`](TokenPnlBaseBuilder::buys)
    /// - [`current_price`](TokenPnlBaseBuilder::current_price)
    /// - [`market_cap`](TokenPnlBaseBuilder::market_cap)
    /// - [`position_pct`](TokenPnlBaseBuilder::position_pct)
    /// - [`profit`](TokenPnlBaseBuilder::profit)
    /// - [`remaining_tokens`](TokenPnlBaseBuilder::remaining_tokens)
    /// - [`sells`](TokenPnlBaseBuilder::sells)
    /// - [`token`](TokenPnlBaseBuilder::token)
    /// - [`total_fees`](TokenPnlBaseBuilder::total_fees)
    /// - [`total_tokens`](TokenPnlBaseBuilder::total_tokens)
    /// - [`unrealized_profit_pct`](TokenPnlBaseBuilder::unrealized_profit_pct)
    /// - [`unrealized_profit_usd`](TokenPnlBaseBuilder::unrealized_profit_usd)
    pub fn build(self) -> Result<TokenPnlBase, BuildError> {
        Ok(TokenPnlBase {
            avg_cost_bought: self
                .avg_cost_bought
                .ok_or_else(|| BuildError::missing_field("avg_cost_bought"))?,
            avg_cost_sold: self.avg_cost_sold,
            balance_usd: self
                .balance_usd
                .ok_or_else(|| BuildError::missing_field("balance_usd"))?,
            bought_usd: self
                .bought_usd
                .ok_or_else(|| BuildError::missing_field("bought_usd"))?,
            buys: self.buys.ok_or_else(|| BuildError::missing_field("buys"))?,
            current_price: self
                .current_price
                .ok_or_else(|| BuildError::missing_field("current_price"))?,
            holding_duration_seconds: self.holding_duration_seconds,
            market_cap: self
                .market_cap
                .ok_or_else(|| BuildError::missing_field("market_cap"))?,
            pnl_volume_ratio: self.pnl_volume_ratio,
            position_pct: self
                .position_pct
                .ok_or_else(|| BuildError::missing_field("position_pct"))?,
            profit: self
                .profit
                .ok_or_else(|| BuildError::missing_field("profit"))?,
            profit_pct: self.profit_pct,
            remaining_tokens: self
                .remaining_tokens
                .ok_or_else(|| BuildError::missing_field("remaining_tokens"))?,
            sells: self
                .sells
                .ok_or_else(|| BuildError::missing_field("sells"))?,
            sold_usd: self.sold_usd,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
            total_fees: self
                .total_fees
                .ok_or_else(|| BuildError::missing_field("total_fees"))?,
            total_tokens: self
                .total_tokens
                .ok_or_else(|| BuildError::missing_field("total_tokens"))?,
            total_trading_days: self.total_trading_days,
            total_volume: self.total_volume,
            unrealized_profit_pct: self
                .unrealized_profit_pct
                .ok_or_else(|| BuildError::missing_field("unrealized_profit_pct"))?,
            unrealized_profit_usd: self
                .unrealized_profit_usd
                .ok_or_else(|| BuildError::missing_field("unrealized_profit_usd"))?,
        })
    }
}
