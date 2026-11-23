pub use crate::prelude::*;

/// One exchange fill of the deposit wallet, from indexed Polygon logs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PolymarketTrade {
    /// Outcome token ID.
    pub asset: String,
    #[serde(rename = "blockNumber")]
    pub block_number: i64,
    /// Market condition ID. Null for an order not placed through this API.
    #[serde(rename = "conditionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition_id: Option<String>,
    /// Fee in pUSD, decimal string.
    pub fee: String,
    /// `transactionHash:logIndex`.
    pub id: String,
    #[serde(rename = "orderHash")]
    pub order_hash: String,
    /// Price per share, decimal string.
    pub price: String,
    #[serde(rename = "proxyWallet")]
    pub proxy_wallet: String,
    pub side: PolymarketOrderSide,
    /// Shares, decimal string.
    pub size: String,
    /// Block time, Unix seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
    #[serde(rename = "transactionHash")]
    pub transaction_hash: String,
    /// pUSD paid or received, decimal string.
    #[serde(rename = "usdcSize")]
    pub usdc_size: String,
}

impl PolymarketTrade {
    pub fn builder() -> PolymarketTradeBuilder {
        <PolymarketTradeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketTradeBuilder {
    asset: Option<String>,
    block_number: Option<i64>,
    condition_id: Option<String>,
    fee: Option<String>,
    id: Option<String>,
    order_hash: Option<String>,
    price: Option<String>,
    proxy_wallet: Option<String>,
    side: Option<PolymarketOrderSide>,
    size: Option<String>,
    timestamp: Option<i64>,
    transaction_hash: Option<String>,
    usdc_size: Option<String>,
}

impl PolymarketTradeBuilder {
    pub fn asset(mut self, value: impl Into<String>) -> Self {
        self.asset = Some(value.into());
        self
    }

    pub fn block_number(mut self, value: i64) -> Self {
        self.block_number = Some(value);
        self
    }

    pub fn condition_id(mut self, value: impl Into<String>) -> Self {
        self.condition_id = Some(value.into());
        self
    }

    pub fn fee(mut self, value: impl Into<String>) -> Self {
        self.fee = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn order_hash(mut self, value: impl Into<String>) -> Self {
        self.order_hash = Some(value.into());
        self
    }

    pub fn price(mut self, value: impl Into<String>) -> Self {
        self.price = Some(value.into());
        self
    }

    pub fn proxy_wallet(mut self, value: impl Into<String>) -> Self {
        self.proxy_wallet = Some(value.into());
        self
    }

    pub fn side(mut self, value: PolymarketOrderSide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn size(mut self, value: impl Into<String>) -> Self {
        self.size = Some(value.into());
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn transaction_hash(mut self, value: impl Into<String>) -> Self {
        self.transaction_hash = Some(value.into());
        self
    }

    pub fn usdc_size(mut self, value: impl Into<String>) -> Self {
        self.usdc_size = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketTrade`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset`](PolymarketTradeBuilder::asset)
    /// - [`block_number`](PolymarketTradeBuilder::block_number)
    /// - [`fee`](PolymarketTradeBuilder::fee)
    /// - [`id`](PolymarketTradeBuilder::id)
    /// - [`order_hash`](PolymarketTradeBuilder::order_hash)
    /// - [`price`](PolymarketTradeBuilder::price)
    /// - [`proxy_wallet`](PolymarketTradeBuilder::proxy_wallet)
    /// - [`side`](PolymarketTradeBuilder::side)
    /// - [`size`](PolymarketTradeBuilder::size)
    /// - [`transaction_hash`](PolymarketTradeBuilder::transaction_hash)
    /// - [`usdc_size`](PolymarketTradeBuilder::usdc_size)
    pub fn build(self) -> Result<PolymarketTrade, BuildError> {
        Ok(PolymarketTrade {
            asset: self
                .asset
                .ok_or_else(|| BuildError::missing_field("asset"))?,
            block_number: self
                .block_number
                .ok_or_else(|| BuildError::missing_field("block_number"))?,
            condition_id: self.condition_id,
            fee: self.fee.ok_or_else(|| BuildError::missing_field("fee"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            order_hash: self
                .order_hash
                .ok_or_else(|| BuildError::missing_field("order_hash"))?,
            price: self
                .price
                .ok_or_else(|| BuildError::missing_field("price"))?,
            proxy_wallet: self
                .proxy_wallet
                .ok_or_else(|| BuildError::missing_field("proxy_wallet"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            size: self.size.ok_or_else(|| BuildError::missing_field("size"))?,
            timestamp: self.timestamp,
            transaction_hash: self
                .transaction_hash
                .ok_or_else(|| BuildError::missing_field("transaction_hash"))?,
            usdc_size: self
                .usdc_size
                .ok_or_else(|| BuildError::missing_field("usdc_size"))?,
        })
    }
}
