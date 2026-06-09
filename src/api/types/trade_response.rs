pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeResponse {
    #[serde(rename = "avgEntryMcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_entry_mcap: Option<StringEncodedDecimal>,
    #[serde(rename = "avgEntryPriceUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_entry_price_usd: Option<StringEncodedDecimal>,
    #[serde(rename = "bestPairAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub best_pair_address: Option<String>,
    #[serde(default)]
    pub bought: TradeBoughtInfo,
    pub chain: SupportedChainName,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(rename = "currentMcapUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_mcap_usd: Option<StringEncodedDecimal>,
    #[serde(rename = "currentValuePeg")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_value_peg: Option<StringEncodedDecimal>,
    #[serde(rename = "currentValueUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_value_usd: Option<StringEncodedDecimal>,
    #[serde(default)]
    pub id: i64,
    #[serde(rename = "metTargets")]
    #[serde(default)]
    pub met_targets: Vec<MetTargetResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiplier: Option<StringEncodedDecimal>,
    #[serde(rename = "orderAmountPeg")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_amount_peg: Option<StringEncodedDecimal>,
    pub origin: TradeOrigin,
    #[serde(rename = "pnlUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pnl_usd: Option<StringEncodedDecimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<PositionResponse>,
    #[serde(default)]
    pub profit: TradeProfitInfo,
    #[serde(rename = "sellHistory")]
    #[serde(default)]
    pub sell_history: SellHistoryResponse,
    #[serde(default)]
    pub sold: TradeSoldInfo,
    pub status: TradeStatus,
    #[serde(default)]
    pub swaps: Vec<SwapResponse>,
    #[serde(default)]
    pub token: TradeTokenInfo,
    #[serde(rename = "tokenPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_price: Option<StringEncodedDecimal>,
    #[serde(rename = "totalSupplyFormatted")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_supply_formatted: Option<StringEncodedDecimal>,
    #[serde(rename = "tradeType")]
    pub trade_type: OrderType,
    #[serde(rename = "updatedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "walletAddress")]
    #[serde(default)]
    pub wallet_address: Address,
}

impl TradeResponse {
    pub fn builder() -> TradeResponseBuilder {
        <TradeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeResponseBuilder {
    avg_entry_mcap: Option<StringEncodedDecimal>,
    avg_entry_price_usd: Option<StringEncodedDecimal>,
    best_pair_address: Option<String>,
    bought: Option<TradeBoughtInfo>,
    chain: Option<SupportedChainName>,
    created_at: Option<DateTime<FixedOffset>>,
    current_mcap_usd: Option<StringEncodedDecimal>,
    current_value_peg: Option<StringEncodedDecimal>,
    current_value_usd: Option<StringEncodedDecimal>,
    id: Option<i64>,
    met_targets: Option<Vec<MetTargetResponse>>,
    multiplier: Option<StringEncodedDecimal>,
    order_amount_peg: Option<StringEncodedDecimal>,
    origin: Option<TradeOrigin>,
    pnl_usd: Option<StringEncodedDecimal>,
    position: Option<PositionResponse>,
    profit: Option<TradeProfitInfo>,
    sell_history: Option<SellHistoryResponse>,
    sold: Option<TradeSoldInfo>,
    status: Option<TradeStatus>,
    swaps: Option<Vec<SwapResponse>>,
    token: Option<TradeTokenInfo>,
    token_price: Option<StringEncodedDecimal>,
    total_supply_formatted: Option<StringEncodedDecimal>,
    trade_type: Option<OrderType>,
    updated_at: Option<DateTime<FixedOffset>>,
    wallet_address: Option<Address>,
}

impl TradeResponseBuilder {
    pub fn avg_entry_mcap(mut self, value: StringEncodedDecimal) -> Self {
        self.avg_entry_mcap = Some(value);
        self
    }

    pub fn avg_entry_price_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.avg_entry_price_usd = Some(value);
        self
    }

    pub fn best_pair_address(mut self, value: impl Into<String>) -> Self {
        self.best_pair_address = Some(value.into());
        self
    }

    pub fn bought(mut self, value: TradeBoughtInfo) -> Self {
        self.bought = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn current_mcap_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.current_mcap_usd = Some(value);
        self
    }

    pub fn current_value_peg(mut self, value: StringEncodedDecimal) -> Self {
        self.current_value_peg = Some(value);
        self
    }

    pub fn current_value_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.current_value_usd = Some(value);
        self
    }

    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn met_targets(mut self, value: Vec<MetTargetResponse>) -> Self {
        self.met_targets = Some(value);
        self
    }

    pub fn multiplier(mut self, value: StringEncodedDecimal) -> Self {
        self.multiplier = Some(value);
        self
    }

    pub fn order_amount_peg(mut self, value: StringEncodedDecimal) -> Self {
        self.order_amount_peg = Some(value);
        self
    }

    pub fn origin(mut self, value: TradeOrigin) -> Self {
        self.origin = Some(value);
        self
    }

    pub fn pnl_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.pnl_usd = Some(value);
        self
    }

    pub fn position(mut self, value: PositionResponse) -> Self {
        self.position = Some(value);
        self
    }

    pub fn profit(mut self, value: TradeProfitInfo) -> Self {
        self.profit = Some(value);
        self
    }

    pub fn sell_history(mut self, value: SellHistoryResponse) -> Self {
        self.sell_history = Some(value);
        self
    }

    pub fn sold(mut self, value: TradeSoldInfo) -> Self {
        self.sold = Some(value);
        self
    }

    pub fn status(mut self, value: TradeStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn swaps(mut self, value: Vec<SwapResponse>) -> Self {
        self.swaps = Some(value);
        self
    }

    pub fn token(mut self, value: TradeTokenInfo) -> Self {
        self.token = Some(value);
        self
    }

    pub fn token_price(mut self, value: StringEncodedDecimal) -> Self {
        self.token_price = Some(value);
        self
    }

    pub fn total_supply_formatted(mut self, value: StringEncodedDecimal) -> Self {
        self.total_supply_formatted = Some(value);
        self
    }

    pub fn trade_type(mut self, value: OrderType) -> Self {
        self.trade_type = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bought`](TradeResponseBuilder::bought)
    /// - [`chain`](TradeResponseBuilder::chain)
    /// - [`created_at`](TradeResponseBuilder::created_at)
    /// - [`id`](TradeResponseBuilder::id)
    /// - [`met_targets`](TradeResponseBuilder::met_targets)
    /// - [`origin`](TradeResponseBuilder::origin)
    /// - [`profit`](TradeResponseBuilder::profit)
    /// - [`sell_history`](TradeResponseBuilder::sell_history)
    /// - [`sold`](TradeResponseBuilder::sold)
    /// - [`status`](TradeResponseBuilder::status)
    /// - [`swaps`](TradeResponseBuilder::swaps)
    /// - [`token`](TradeResponseBuilder::token)
    /// - [`trade_type`](TradeResponseBuilder::trade_type)
    /// - [`wallet_address`](TradeResponseBuilder::wallet_address)
    pub fn build(self) -> Result<TradeResponse, BuildError> {
        Ok(TradeResponse {
            avg_entry_mcap: self.avg_entry_mcap,
            avg_entry_price_usd: self.avg_entry_price_usd,
            best_pair_address: self.best_pair_address,
            bought: self
                .bought
                .ok_or_else(|| BuildError::missing_field("bought"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            current_mcap_usd: self.current_mcap_usd,
            current_value_peg: self.current_value_peg,
            current_value_usd: self.current_value_usd,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            met_targets: self
                .met_targets
                .ok_or_else(|| BuildError::missing_field("met_targets"))?,
            multiplier: self.multiplier,
            order_amount_peg: self.order_amount_peg,
            origin: self
                .origin
                .ok_or_else(|| BuildError::missing_field("origin"))?,
            pnl_usd: self.pnl_usd,
            position: self.position,
            profit: self
                .profit
                .ok_or_else(|| BuildError::missing_field("profit"))?,
            sell_history: self
                .sell_history
                .ok_or_else(|| BuildError::missing_field("sell_history"))?,
            sold: self.sold.ok_or_else(|| BuildError::missing_field("sold"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            swaps: self
                .swaps
                .ok_or_else(|| BuildError::missing_field("swaps"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
            token_price: self.token_price,
            total_supply_formatted: self.total_supply_formatted,
            trade_type: self
                .trade_type
                .ok_or_else(|| BuildError::missing_field("trade_type"))?,
            updated_at: self.updated_at,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
