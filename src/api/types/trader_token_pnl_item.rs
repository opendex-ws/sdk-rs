pub use crate::prelude::*;

/// Trading activity, position, valuation, fees, and realized and unrealized PnL for one token held or previously traded by a trader. USD fields are dollar amounts, token fields are token amounts, percentage fields use percentage points, and paired string fields preserve exact decimal values.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TraderTokenPnlItem {
    /// Average USD paid per token bought.
    #[serde(rename = "avgCostBought")]
    #[serde(with = "crate::core::number_serializers")]
    pub avg_cost_bought: f64,
    /// Exact decimal string for `avgCostBought`.
    #[serde(rename = "avgCostBoughtStr")]
    pub avg_cost_bought_str: String,
    /// Average USD received per token sold. Omitted when none were sold.
    #[serde(rename = "avgCostSold")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub avg_cost_sold: Option<f64>,
    /// Exact decimal string for `avgCostSold`.
    #[serde(rename = "avgCostSoldStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_cost_sold_str: Option<String>,
    /// Share of total supply the remaining tokens represent.
    #[serde(rename = "balancePctOfSupply")]
    #[serde(with = "crate::core::number_serializers")]
    pub balance_pct_of_supply: f64,
    /// Exact decimal string for `balancePctOfSupply`.
    #[serde(rename = "balancePctOfSupplyStr")]
    pub balance_pct_of_supply_str: String,
    /// Current USD value of the remaining tokens.
    #[serde(rename = "balanceUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub balance_usd: f64,
    /// Exact decimal string for `balanceUsd`.
    #[serde(rename = "balanceUsdStr")]
    pub balance_usd_str: String,
    /// Total recorded purchase value for this position in USD.
    #[serde(rename = "boughtUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub bought_usd: f64,
    /// Exact decimal string for `boughtUsd`.
    #[serde(rename = "boughtUsdStr")]
    pub bought_usd_str: String,
    /// Buys recorded for this token.
    pub buys: i64,
    /// Current market capitalization of the token in USD.
    #[serde(rename = "currentMarketCapUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub current_market_cap_usd: f64,
    /// Exact decimal string for `currentMarketCapUsd`.
    #[serde(rename = "currentMarketCapUsdStr")]
    pub current_market_cap_usd_str: String,
    /// Current token price in USD per token.
    #[serde(rename = "currentPriceUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub current_price_usd: f64,
    /// Exact decimal string for `currentPriceUsd`.
    #[serde(rename = "currentPriceUsdStr")]
    pub current_price_usd_str: String,
    /// Total time the trader has held this token position, in seconds. Omitted when unavailable.
    #[serde(rename = "holdingDurationSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holding_duration_seconds: Option<i64>,
    /// Daily cumulative PnL in USD for this position over the last 90 days.
    #[serde(rename = "pnlSparkline")]
    pub pnl_sparkline: TraderTokenPnlSparkline,
    /// Profit or loss divided by total trading volume, as a plain ratio rather than a percentage. Omitted when there was no volume.
    #[serde(rename = "pnlVolumeRatio")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub pnl_volume_ratio: Option<f64>,
    /// Exact decimal string for `pnlVolumeRatio`.
    #[serde(rename = "pnlVolumeRatioStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pnl_volume_ratio_str: Option<String>,
    /// Realized profit or loss as a share of the USD spent buying. Omitted when nothing was bought.
    #[serde(rename = "profitPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub profit_pct: Option<f64>,
    /// Realized profit or loss on this token, in USD.
    #[serde(rename = "profitUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub profit_usd: f64,
    /// Exact decimal string for `profitUsd`.
    #[serde(rename = "profitUsdStr")]
    pub profit_usd_str: String,
    /// Tokens still held in this position.
    #[serde(rename = "remainingTokens")]
    #[serde(with = "crate::core::number_serializers")]
    pub remaining_tokens: f64,
    /// Exact decimal string for `remainingTokens`.
    #[serde(rename = "remainingTokensStr")]
    pub remaining_tokens_str: String,
    /// Sells recorded for this token.
    pub sells: i64,
    /// Total USD received from sales of this token.
    #[serde(rename = "soldUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub sold_usd: Option<f64>,
    /// Exact decimal string for `soldUsd`.
    #[serde(rename = "soldUsdStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sold_usd_str: Option<String>,
    /// `ACTIVE` while at least 1% of the tokens bought remain; otherwise `PAUSED`.
    pub status: TraderTokenPnlItemStatus,
    /// Address of the token.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
    /// Decimals the token uses on chain.
    #[serde(rename = "tokenDecimals")]
    pub token_decimals: i64,
    /// Human-readable name of the token.
    #[serde(rename = "tokenName")]
    pub token_name: String,
    /// Short trading symbol of the token.
    #[serde(rename = "tokenSymbol")]
    pub token_symbol: String,
    /// Trading fees paid on this position, in USD.
    #[serde(rename = "totalFeesUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_fees_usd: f64,
    /// Exact decimal string for `totalFeesUsd`.
    #[serde(rename = "totalFeesUsdStr")]
    pub total_fees_usd_str: String,
    /// Total tokens bought for this position.
    #[serde(rename = "totalTokens")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_tokens: f64,
    /// Exact decimal string for `totalTokens`.
    #[serde(rename = "totalTokensStr")]
    pub total_tokens_str: String,
    /// Days of trading activity in the range. `NINETY_DAY` counts distinct UTC dates with data; the shorter ranges count whole days since the first swap.
    #[serde(rename = "totalTradingDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_trading_days: Option<i64>,
    /// Buy volume plus sell volume for this token, in USD.
    #[serde(rename = "totalVolumeUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_volume_usd: Option<f64>,
    /// Exact decimal string for `totalVolumeUsd`.
    #[serde(rename = "totalVolumeUsdStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_volume_usd_str: Option<String>,
    /// Unrealized profit or loss as a share of the remaining position's cost. Reports 0 when that cost is not positive.
    #[serde(rename = "unrealizedProfitPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub unrealized_profit_pct: f64,
    /// Current value of the remaining tokens minus what those tokens cost.
    #[serde(rename = "unrealizedProfitUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub unrealized_profit_usd: f64,
    /// Exact decimal string for `unrealizedProfitUsd`.
    #[serde(rename = "unrealizedProfitUsdStr")]
    pub unrealized_profit_usd_str: String,
}

impl TraderTokenPnlItem {
    pub fn builder() -> TraderTokenPnlItemBuilder {
        <TraderTokenPnlItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderTokenPnlItemBuilder {
    avg_cost_bought: Option<f64>,
    avg_cost_bought_str: Option<String>,
    avg_cost_sold: Option<f64>,
    avg_cost_sold_str: Option<String>,
    balance_pct_of_supply: Option<f64>,
    balance_pct_of_supply_str: Option<String>,
    balance_usd: Option<f64>,
    balance_usd_str: Option<String>,
    bought_usd: Option<f64>,
    bought_usd_str: Option<String>,
    buys: Option<i64>,
    current_market_cap_usd: Option<f64>,
    current_market_cap_usd_str: Option<String>,
    current_price_usd: Option<f64>,
    current_price_usd_str: Option<String>,
    holding_duration_seconds: Option<i64>,
    pnl_sparkline: Option<TraderTokenPnlSparkline>,
    pnl_volume_ratio: Option<f64>,
    pnl_volume_ratio_str: Option<String>,
    profit_pct: Option<f64>,
    profit_usd: Option<f64>,
    profit_usd_str: Option<String>,
    remaining_tokens: Option<f64>,
    remaining_tokens_str: Option<String>,
    sells: Option<i64>,
    sold_usd: Option<f64>,
    sold_usd_str: Option<String>,
    status: Option<TraderTokenPnlItemStatus>,
    token_address: Option<String>,
    token_decimals: Option<i64>,
    token_name: Option<String>,
    token_symbol: Option<String>,
    total_fees_usd: Option<f64>,
    total_fees_usd_str: Option<String>,
    total_tokens: Option<f64>,
    total_tokens_str: Option<String>,
    total_trading_days: Option<i64>,
    total_volume_usd: Option<f64>,
    total_volume_usd_str: Option<String>,
    unrealized_profit_pct: Option<f64>,
    unrealized_profit_usd: Option<f64>,
    unrealized_profit_usd_str: Option<String>,
}

impl TraderTokenPnlItemBuilder {
    pub fn avg_cost_bought(mut self, value: f64) -> Self {
        self.avg_cost_bought = Some(value);
        self
    }

    pub fn avg_cost_bought_str(mut self, value: impl Into<String>) -> Self {
        self.avg_cost_bought_str = Some(value.into());
        self
    }

    pub fn avg_cost_sold(mut self, value: f64) -> Self {
        self.avg_cost_sold = Some(value);
        self
    }

    pub fn avg_cost_sold_str(mut self, value: impl Into<String>) -> Self {
        self.avg_cost_sold_str = Some(value.into());
        self
    }

    pub fn balance_pct_of_supply(mut self, value: f64) -> Self {
        self.balance_pct_of_supply = Some(value);
        self
    }

    pub fn balance_pct_of_supply_str(mut self, value: impl Into<String>) -> Self {
        self.balance_pct_of_supply_str = Some(value.into());
        self
    }

    pub fn balance_usd(mut self, value: f64) -> Self {
        self.balance_usd = Some(value);
        self
    }

    pub fn balance_usd_str(mut self, value: impl Into<String>) -> Self {
        self.balance_usd_str = Some(value.into());
        self
    }

    pub fn bought_usd(mut self, value: f64) -> Self {
        self.bought_usd = Some(value);
        self
    }

    pub fn bought_usd_str(mut self, value: impl Into<String>) -> Self {
        self.bought_usd_str = Some(value.into());
        self
    }

    pub fn buys(mut self, value: i64) -> Self {
        self.buys = Some(value);
        self
    }

    pub fn current_market_cap_usd(mut self, value: f64) -> Self {
        self.current_market_cap_usd = Some(value);
        self
    }

    pub fn current_market_cap_usd_str(mut self, value: impl Into<String>) -> Self {
        self.current_market_cap_usd_str = Some(value.into());
        self
    }

    pub fn current_price_usd(mut self, value: f64) -> Self {
        self.current_price_usd = Some(value);
        self
    }

    pub fn current_price_usd_str(mut self, value: impl Into<String>) -> Self {
        self.current_price_usd_str = Some(value.into());
        self
    }

    pub fn holding_duration_seconds(mut self, value: i64) -> Self {
        self.holding_duration_seconds = Some(value);
        self
    }

    pub fn pnl_sparkline(mut self, value: TraderTokenPnlSparkline) -> Self {
        self.pnl_sparkline = Some(value);
        self
    }

    pub fn pnl_volume_ratio(mut self, value: f64) -> Self {
        self.pnl_volume_ratio = Some(value);
        self
    }

    pub fn pnl_volume_ratio_str(mut self, value: impl Into<String>) -> Self {
        self.pnl_volume_ratio_str = Some(value.into());
        self
    }

    pub fn profit_pct(mut self, value: f64) -> Self {
        self.profit_pct = Some(value);
        self
    }

    pub fn profit_usd(mut self, value: f64) -> Self {
        self.profit_usd = Some(value);
        self
    }

    pub fn profit_usd_str(mut self, value: impl Into<String>) -> Self {
        self.profit_usd_str = Some(value.into());
        self
    }

    pub fn remaining_tokens(mut self, value: f64) -> Self {
        self.remaining_tokens = Some(value);
        self
    }

    pub fn remaining_tokens_str(mut self, value: impl Into<String>) -> Self {
        self.remaining_tokens_str = Some(value.into());
        self
    }

    pub fn sells(mut self, value: i64) -> Self {
        self.sells = Some(value);
        self
    }

    pub fn sold_usd(mut self, value: f64) -> Self {
        self.sold_usd = Some(value);
        self
    }

    pub fn sold_usd_str(mut self, value: impl Into<String>) -> Self {
        self.sold_usd_str = Some(value.into());
        self
    }

    pub fn status(mut self, value: TraderTokenPnlItemStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    pub fn token_decimals(mut self, value: i64) -> Self {
        self.token_decimals = Some(value);
        self
    }

    pub fn token_name(mut self, value: impl Into<String>) -> Self {
        self.token_name = Some(value.into());
        self
    }

    pub fn token_symbol(mut self, value: impl Into<String>) -> Self {
        self.token_symbol = Some(value.into());
        self
    }

    pub fn total_fees_usd(mut self, value: f64) -> Self {
        self.total_fees_usd = Some(value);
        self
    }

    pub fn total_fees_usd_str(mut self, value: impl Into<String>) -> Self {
        self.total_fees_usd_str = Some(value.into());
        self
    }

    pub fn total_tokens(mut self, value: f64) -> Self {
        self.total_tokens = Some(value);
        self
    }

    pub fn total_tokens_str(mut self, value: impl Into<String>) -> Self {
        self.total_tokens_str = Some(value.into());
        self
    }

    pub fn total_trading_days(mut self, value: i64) -> Self {
        self.total_trading_days = Some(value);
        self
    }

    pub fn total_volume_usd(mut self, value: f64) -> Self {
        self.total_volume_usd = Some(value);
        self
    }

    pub fn total_volume_usd_str(mut self, value: impl Into<String>) -> Self {
        self.total_volume_usd_str = Some(value.into());
        self
    }

    pub fn unrealized_profit_pct(mut self, value: f64) -> Self {
        self.unrealized_profit_pct = Some(value);
        self
    }

    pub fn unrealized_profit_usd(mut self, value: f64) -> Self {
        self.unrealized_profit_usd = Some(value);
        self
    }

    pub fn unrealized_profit_usd_str(mut self, value: impl Into<String>) -> Self {
        self.unrealized_profit_usd_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TraderTokenPnlItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`avg_cost_bought`](TraderTokenPnlItemBuilder::avg_cost_bought)
    /// - [`avg_cost_bought_str`](TraderTokenPnlItemBuilder::avg_cost_bought_str)
    /// - [`balance_pct_of_supply`](TraderTokenPnlItemBuilder::balance_pct_of_supply)
    /// - [`balance_pct_of_supply_str`](TraderTokenPnlItemBuilder::balance_pct_of_supply_str)
    /// - [`balance_usd`](TraderTokenPnlItemBuilder::balance_usd)
    /// - [`balance_usd_str`](TraderTokenPnlItemBuilder::balance_usd_str)
    /// - [`bought_usd`](TraderTokenPnlItemBuilder::bought_usd)
    /// - [`bought_usd_str`](TraderTokenPnlItemBuilder::bought_usd_str)
    /// - [`buys`](TraderTokenPnlItemBuilder::buys)
    /// - [`current_market_cap_usd`](TraderTokenPnlItemBuilder::current_market_cap_usd)
    /// - [`current_market_cap_usd_str`](TraderTokenPnlItemBuilder::current_market_cap_usd_str)
    /// - [`current_price_usd`](TraderTokenPnlItemBuilder::current_price_usd)
    /// - [`current_price_usd_str`](TraderTokenPnlItemBuilder::current_price_usd_str)
    /// - [`pnl_sparkline`](TraderTokenPnlItemBuilder::pnl_sparkline)
    /// - [`profit_usd`](TraderTokenPnlItemBuilder::profit_usd)
    /// - [`profit_usd_str`](TraderTokenPnlItemBuilder::profit_usd_str)
    /// - [`remaining_tokens`](TraderTokenPnlItemBuilder::remaining_tokens)
    /// - [`remaining_tokens_str`](TraderTokenPnlItemBuilder::remaining_tokens_str)
    /// - [`sells`](TraderTokenPnlItemBuilder::sells)
    /// - [`status`](TraderTokenPnlItemBuilder::status)
    /// - [`token_address`](TraderTokenPnlItemBuilder::token_address)
    /// - [`token_decimals`](TraderTokenPnlItemBuilder::token_decimals)
    /// - [`token_name`](TraderTokenPnlItemBuilder::token_name)
    /// - [`token_symbol`](TraderTokenPnlItemBuilder::token_symbol)
    /// - [`total_fees_usd`](TraderTokenPnlItemBuilder::total_fees_usd)
    /// - [`total_fees_usd_str`](TraderTokenPnlItemBuilder::total_fees_usd_str)
    /// - [`total_tokens`](TraderTokenPnlItemBuilder::total_tokens)
    /// - [`total_tokens_str`](TraderTokenPnlItemBuilder::total_tokens_str)
    /// - [`unrealized_profit_pct`](TraderTokenPnlItemBuilder::unrealized_profit_pct)
    /// - [`unrealized_profit_usd`](TraderTokenPnlItemBuilder::unrealized_profit_usd)
    /// - [`unrealized_profit_usd_str`](TraderTokenPnlItemBuilder::unrealized_profit_usd_str)
    pub fn build(self) -> Result<TraderTokenPnlItem, BuildError> {
        Ok(TraderTokenPnlItem {
            avg_cost_bought: self
                .avg_cost_bought
                .ok_or_else(|| BuildError::missing_field("avg_cost_bought"))?,
            avg_cost_bought_str: self
                .avg_cost_bought_str
                .ok_or_else(|| BuildError::missing_field("avg_cost_bought_str"))?,
            avg_cost_sold: self.avg_cost_sold,
            avg_cost_sold_str: self.avg_cost_sold_str,
            balance_pct_of_supply: self
                .balance_pct_of_supply
                .ok_or_else(|| BuildError::missing_field("balance_pct_of_supply"))?,
            balance_pct_of_supply_str: self
                .balance_pct_of_supply_str
                .ok_or_else(|| BuildError::missing_field("balance_pct_of_supply_str"))?,
            balance_usd: self
                .balance_usd
                .ok_or_else(|| BuildError::missing_field("balance_usd"))?,
            balance_usd_str: self
                .balance_usd_str
                .ok_or_else(|| BuildError::missing_field("balance_usd_str"))?,
            bought_usd: self
                .bought_usd
                .ok_or_else(|| BuildError::missing_field("bought_usd"))?,
            bought_usd_str: self
                .bought_usd_str
                .ok_or_else(|| BuildError::missing_field("bought_usd_str"))?,
            buys: self.buys.ok_or_else(|| BuildError::missing_field("buys"))?,
            current_market_cap_usd: self
                .current_market_cap_usd
                .ok_or_else(|| BuildError::missing_field("current_market_cap_usd"))?,
            current_market_cap_usd_str: self
                .current_market_cap_usd_str
                .ok_or_else(|| BuildError::missing_field("current_market_cap_usd_str"))?,
            current_price_usd: self
                .current_price_usd
                .ok_or_else(|| BuildError::missing_field("current_price_usd"))?,
            current_price_usd_str: self
                .current_price_usd_str
                .ok_or_else(|| BuildError::missing_field("current_price_usd_str"))?,
            holding_duration_seconds: self.holding_duration_seconds,
            pnl_sparkline: self
                .pnl_sparkline
                .ok_or_else(|| BuildError::missing_field("pnl_sparkline"))?,
            pnl_volume_ratio: self.pnl_volume_ratio,
            pnl_volume_ratio_str: self.pnl_volume_ratio_str,
            profit_pct: self.profit_pct,
            profit_usd: self
                .profit_usd
                .ok_or_else(|| BuildError::missing_field("profit_usd"))?,
            profit_usd_str: self
                .profit_usd_str
                .ok_or_else(|| BuildError::missing_field("profit_usd_str"))?,
            remaining_tokens: self
                .remaining_tokens
                .ok_or_else(|| BuildError::missing_field("remaining_tokens"))?,
            remaining_tokens_str: self
                .remaining_tokens_str
                .ok_or_else(|| BuildError::missing_field("remaining_tokens_str"))?,
            sells: self
                .sells
                .ok_or_else(|| BuildError::missing_field("sells"))?,
            sold_usd: self.sold_usd,
            sold_usd_str: self.sold_usd_str,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            token_decimals: self
                .token_decimals
                .ok_or_else(|| BuildError::missing_field("token_decimals"))?,
            token_name: self
                .token_name
                .ok_or_else(|| BuildError::missing_field("token_name"))?,
            token_symbol: self
                .token_symbol
                .ok_or_else(|| BuildError::missing_field("token_symbol"))?,
            total_fees_usd: self
                .total_fees_usd
                .ok_or_else(|| BuildError::missing_field("total_fees_usd"))?,
            total_fees_usd_str: self
                .total_fees_usd_str
                .ok_or_else(|| BuildError::missing_field("total_fees_usd_str"))?,
            total_tokens: self
                .total_tokens
                .ok_or_else(|| BuildError::missing_field("total_tokens"))?,
            total_tokens_str: self
                .total_tokens_str
                .ok_or_else(|| BuildError::missing_field("total_tokens_str"))?,
            total_trading_days: self.total_trading_days,
            total_volume_usd: self.total_volume_usd,
            total_volume_usd_str: self.total_volume_usd_str,
            unrealized_profit_pct: self
                .unrealized_profit_pct
                .ok_or_else(|| BuildError::missing_field("unrealized_profit_pct"))?,
            unrealized_profit_usd: self
                .unrealized_profit_usd
                .ok_or_else(|| BuildError::missing_field("unrealized_profit_usd"))?,
            unrealized_profit_usd_str: self
                .unrealized_profit_usd_str
                .ok_or_else(|| BuildError::missing_field("unrealized_profit_usd_str"))?,
        })
    }
}
