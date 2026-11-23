pub use crate::prelude::*;

/// Common trade data identifying the token and chain, with timestamps, entry metrics, totals, fees, PnL, automation details, confirmed swaps, and met targets.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeBase {
    /// The bots that opened this trade, if any.
    pub automation: TradeAutomation,
    /// Market capitalization implied by `avgEntryPrice`. Both values are 0 before any buy confirms.
    #[serde(rename = "avgEntryMcap")]
    pub avg_entry_mcap: TradeBaseAvgEntryMcap,
    /// Average price paid per token across confirmed buys, excluding fees. Both values are 0 before any buy confirms.
    #[serde(rename = "avgEntryPrice")]
    pub avg_entry_price: TradeBaseAvgEntryPrice,
    /// Address of the pair used by the trade's earliest confirmed swap. Later swaps may use a different pair.
    #[serde(rename = "bestPairAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub best_pair_address: Option<String>,
    /// Chain the trade happened on.
    pub chain: TradeBaseChain,
    /// Seconds elapsed since `createdAtTimestamp` when the response was built.
    #[serde(rename = "createdAtAgeSeconds")]
    pub created_at_age_seconds: i64,
    /// Trade creation time as Unix epoch milliseconds.
    #[serde(rename = "createdAtTimestamp")]
    pub created_at_timestamp: i64,
    /// ISO 8601 string for `createdAtTimestamp`.
    #[serde(rename = "createdAtTimestampStr")]
    pub created_at_timestamp_str: String,
    /// Identifier of the trade.
    pub id: i64,
    /// Targets that have already triggered, with the swaps they produced.
    #[serde(rename = "metTargets")]
    pub met_targets: Vec<TradeMetTarget>,
    /// Profit and loss for the trade, counting tokens still held at their current value. Fees are not deducted; see `totalFees`.
    pub pnl: TradeBasePnl,
    /// Confirmed swaps belonging to this trade.
    pub swaps: Vec<TradeBaseSwapsItem>,
    /// Address of the traded token.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
    /// Decimals the token uses on chain.
    #[serde(rename = "tokenDecimals")]
    pub token_decimals: i64,
    /// Name of the traded token.
    #[serde(rename = "tokenName")]
    pub token_name: String,
    /// Ticker symbol of the traded token.
    #[serde(rename = "tokenSymbol")]
    pub token_symbol: String,
    /// Tokens still held from confirmed swaps. Pending swaps do not count, and completed trades report 0.
    #[serde(rename = "tokensRemaining")]
    #[serde(with = "crate::core::number_serializers")]
    pub tokens_remaining: f64,
    /// Total spent on confirmed buys, excluding fees, in USD, native currency, and tokens.
    #[serde(rename = "totalBought")]
    pub total_bought: TradeBaseTotalBought,
    /// Fees paid across the trade's confirmed swaps.
    #[serde(rename = "totalFees")]
    pub total_fees: TradeBaseTotalFees,
    /// Total received from confirmed sells, excluding fees, in USD, native currency, and tokens.
    #[serde(rename = "totalSold")]
    pub total_sold: TradeBaseTotalSold,
    /// Total supply of the traded token.
    #[serde(rename = "totalSupply")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_supply: f64,
    /// Seconds elapsed since `updatedAtTimestamp` when the response was built.
    #[serde(rename = "updatedAtAgeSeconds")]
    pub updated_at_age_seconds: i64,
    /// When the trade was last updated.
    #[serde(rename = "updatedAtTimestamp")]
    pub updated_at_timestamp: i64,
    /// ISO 8601 string for `updatedAtTimestamp`.
    #[serde(rename = "updatedAtTimestampStr")]
    pub updated_at_timestamp_str: String,
}

impl TradeBase {
    pub fn builder() -> TradeBaseBuilder {
        <TradeBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeBaseBuilder {
    automation: Option<TradeAutomation>,
    avg_entry_mcap: Option<TradeBaseAvgEntryMcap>,
    avg_entry_price: Option<TradeBaseAvgEntryPrice>,
    best_pair_address: Option<String>,
    chain: Option<TradeBaseChain>,
    created_at_age_seconds: Option<i64>,
    created_at_timestamp: Option<i64>,
    created_at_timestamp_str: Option<String>,
    id: Option<i64>,
    met_targets: Option<Vec<TradeMetTarget>>,
    pnl: Option<TradeBasePnl>,
    swaps: Option<Vec<TradeBaseSwapsItem>>,
    token_address: Option<String>,
    token_decimals: Option<i64>,
    token_name: Option<String>,
    token_symbol: Option<String>,
    tokens_remaining: Option<f64>,
    total_bought: Option<TradeBaseTotalBought>,
    total_fees: Option<TradeBaseTotalFees>,
    total_sold: Option<TradeBaseTotalSold>,
    total_supply: Option<f64>,
    updated_at_age_seconds: Option<i64>,
    updated_at_timestamp: Option<i64>,
    updated_at_timestamp_str: Option<String>,
}

impl TradeBaseBuilder {
    pub fn automation(mut self, value: TradeAutomation) -> Self {
        self.automation = Some(value);
        self
    }

    pub fn avg_entry_mcap(mut self, value: TradeBaseAvgEntryMcap) -> Self {
        self.avg_entry_mcap = Some(value);
        self
    }

    pub fn avg_entry_price(mut self, value: TradeBaseAvgEntryPrice) -> Self {
        self.avg_entry_price = Some(value);
        self
    }

    pub fn best_pair_address(mut self, value: impl Into<String>) -> Self {
        self.best_pair_address = Some(value.into());
        self
    }

    pub fn chain(mut self, value: TradeBaseChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn created_at_age_seconds(mut self, value: i64) -> Self {
        self.created_at_age_seconds = Some(value);
        self
    }

    pub fn created_at_timestamp(mut self, value: i64) -> Self {
        self.created_at_timestamp = Some(value);
        self
    }

    pub fn created_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.created_at_timestamp_str = Some(value.into());
        self
    }

    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn met_targets(mut self, value: Vec<TradeMetTarget>) -> Self {
        self.met_targets = Some(value);
        self
    }

    pub fn pnl(mut self, value: TradeBasePnl) -> Self {
        self.pnl = Some(value);
        self
    }

    pub fn swaps(mut self, value: Vec<TradeBaseSwapsItem>) -> Self {
        self.swaps = Some(value);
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

    pub fn tokens_remaining(mut self, value: f64) -> Self {
        self.tokens_remaining = Some(value);
        self
    }

    pub fn total_bought(mut self, value: TradeBaseTotalBought) -> Self {
        self.total_bought = Some(value);
        self
    }

    pub fn total_fees(mut self, value: TradeBaseTotalFees) -> Self {
        self.total_fees = Some(value);
        self
    }

    pub fn total_sold(mut self, value: TradeBaseTotalSold) -> Self {
        self.total_sold = Some(value);
        self
    }

    pub fn total_supply(mut self, value: f64) -> Self {
        self.total_supply = Some(value);
        self
    }

    pub fn updated_at_age_seconds(mut self, value: i64) -> Self {
        self.updated_at_age_seconds = Some(value);
        self
    }

    pub fn updated_at_timestamp(mut self, value: i64) -> Self {
        self.updated_at_timestamp = Some(value);
        self
    }

    pub fn updated_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.updated_at_timestamp_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TradeBase`].
    /// This method will fail if any of the following fields are not set:
    /// - [`automation`](TradeBaseBuilder::automation)
    /// - [`avg_entry_mcap`](TradeBaseBuilder::avg_entry_mcap)
    /// - [`avg_entry_price`](TradeBaseBuilder::avg_entry_price)
    /// - [`chain`](TradeBaseBuilder::chain)
    /// - [`created_at_age_seconds`](TradeBaseBuilder::created_at_age_seconds)
    /// - [`created_at_timestamp`](TradeBaseBuilder::created_at_timestamp)
    /// - [`created_at_timestamp_str`](TradeBaseBuilder::created_at_timestamp_str)
    /// - [`id`](TradeBaseBuilder::id)
    /// - [`met_targets`](TradeBaseBuilder::met_targets)
    /// - [`pnl`](TradeBaseBuilder::pnl)
    /// - [`swaps`](TradeBaseBuilder::swaps)
    /// - [`token_address`](TradeBaseBuilder::token_address)
    /// - [`token_decimals`](TradeBaseBuilder::token_decimals)
    /// - [`token_name`](TradeBaseBuilder::token_name)
    /// - [`token_symbol`](TradeBaseBuilder::token_symbol)
    /// - [`tokens_remaining`](TradeBaseBuilder::tokens_remaining)
    /// - [`total_bought`](TradeBaseBuilder::total_bought)
    /// - [`total_fees`](TradeBaseBuilder::total_fees)
    /// - [`total_sold`](TradeBaseBuilder::total_sold)
    /// - [`total_supply`](TradeBaseBuilder::total_supply)
    /// - [`updated_at_age_seconds`](TradeBaseBuilder::updated_at_age_seconds)
    /// - [`updated_at_timestamp`](TradeBaseBuilder::updated_at_timestamp)
    /// - [`updated_at_timestamp_str`](TradeBaseBuilder::updated_at_timestamp_str)
    pub fn build(self) -> Result<TradeBase, BuildError> {
        Ok(TradeBase {
            automation: self
                .automation
                .ok_or_else(|| BuildError::missing_field("automation"))?,
            avg_entry_mcap: self
                .avg_entry_mcap
                .ok_or_else(|| BuildError::missing_field("avg_entry_mcap"))?,
            avg_entry_price: self
                .avg_entry_price
                .ok_or_else(|| BuildError::missing_field("avg_entry_price"))?,
            best_pair_address: self.best_pair_address,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            created_at_age_seconds: self
                .created_at_age_seconds
                .ok_or_else(|| BuildError::missing_field("created_at_age_seconds"))?,
            created_at_timestamp: self
                .created_at_timestamp
                .ok_or_else(|| BuildError::missing_field("created_at_timestamp"))?,
            created_at_timestamp_str: self
                .created_at_timestamp_str
                .ok_or_else(|| BuildError::missing_field("created_at_timestamp_str"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            met_targets: self
                .met_targets
                .ok_or_else(|| BuildError::missing_field("met_targets"))?,
            pnl: self.pnl.ok_or_else(|| BuildError::missing_field("pnl"))?,
            swaps: self
                .swaps
                .ok_or_else(|| BuildError::missing_field("swaps"))?,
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
            tokens_remaining: self
                .tokens_remaining
                .ok_or_else(|| BuildError::missing_field("tokens_remaining"))?,
            total_bought: self
                .total_bought
                .ok_or_else(|| BuildError::missing_field("total_bought"))?,
            total_fees: self
                .total_fees
                .ok_or_else(|| BuildError::missing_field("total_fees"))?,
            total_sold: self
                .total_sold
                .ok_or_else(|| BuildError::missing_field("total_sold"))?,
            total_supply: self
                .total_supply
                .ok_or_else(|| BuildError::missing_field("total_supply"))?,
            updated_at_age_seconds: self
                .updated_at_age_seconds
                .ok_or_else(|| BuildError::missing_field("updated_at_age_seconds"))?,
            updated_at_timestamp: self
                .updated_at_timestamp
                .ok_or_else(|| BuildError::missing_field("updated_at_timestamp"))?,
            updated_at_timestamp_str: self
                .updated_at_timestamp_str
                .ok_or_else(|| BuildError::missing_field("updated_at_timestamp_str"))?,
        })
    }
}
