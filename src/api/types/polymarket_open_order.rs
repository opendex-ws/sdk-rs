pub use crate::prelude::*;

/// One open CLOB order.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PolymarketOpenOrder {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// CLOB order ID (order hash).
    pub id: String,
    /// Market condition ID.
    pub market: String,
    /// For example `GTC`.
    pub order_type: String,
    /// Shares.
    #[serde(with = "crate::core::number_serializers")]
    pub original_size: f64,
    pub outcome: String,
    /// Limit price as the CLOB sends it, usually a decimal string.
    pub price: String,
    pub side: PolymarketOrderSide,
    /// Shares filled so far.
    #[serde(with = "crate::core::number_serializers")]
    pub size_matched: f64,
    /// Shares still open.
    #[serde(with = "crate::core::number_serializers")]
    pub size_remaining: f64,
    /// For example `LIVE`.
    pub status: String,
    /// Outcome token ID.
    pub token_id: String,
}

impl PolymarketOpenOrder {
    pub fn builder() -> PolymarketOpenOrderBuilder {
        <PolymarketOpenOrderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketOpenOrderBuilder {
    created_at: Option<String>,
    id: Option<String>,
    market: Option<String>,
    order_type: Option<String>,
    original_size: Option<f64>,
    outcome: Option<String>,
    price: Option<String>,
    side: Option<PolymarketOrderSide>,
    size_matched: Option<f64>,
    size_remaining: Option<f64>,
    status: Option<String>,
    token_id: Option<String>,
}

impl PolymarketOpenOrderBuilder {
    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn market(mut self, value: impl Into<String>) -> Self {
        self.market = Some(value.into());
        self
    }

    pub fn order_type(mut self, value: impl Into<String>) -> Self {
        self.order_type = Some(value.into());
        self
    }

    pub fn original_size(mut self, value: f64) -> Self {
        self.original_size = Some(value);
        self
    }

    pub fn outcome(mut self, value: impl Into<String>) -> Self {
        self.outcome = Some(value.into());
        self
    }

    pub fn price(mut self, value: impl Into<String>) -> Self {
        self.price = Some(value.into());
        self
    }

    pub fn side(mut self, value: PolymarketOrderSide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn size_matched(mut self, value: f64) -> Self {
        self.size_matched = Some(value);
        self
    }

    pub fn size_remaining(mut self, value: f64) -> Self {
        self.size_remaining = Some(value);
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn token_id(mut self, value: impl Into<String>) -> Self {
        self.token_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketOpenOrder`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PolymarketOpenOrderBuilder::id)
    /// - [`market`](PolymarketOpenOrderBuilder::market)
    /// - [`order_type`](PolymarketOpenOrderBuilder::order_type)
    /// - [`original_size`](PolymarketOpenOrderBuilder::original_size)
    /// - [`outcome`](PolymarketOpenOrderBuilder::outcome)
    /// - [`price`](PolymarketOpenOrderBuilder::price)
    /// - [`side`](PolymarketOpenOrderBuilder::side)
    /// - [`size_matched`](PolymarketOpenOrderBuilder::size_matched)
    /// - [`size_remaining`](PolymarketOpenOrderBuilder::size_remaining)
    /// - [`status`](PolymarketOpenOrderBuilder::status)
    /// - [`token_id`](PolymarketOpenOrderBuilder::token_id)
    pub fn build(self) -> Result<PolymarketOpenOrder, BuildError> {
        Ok(PolymarketOpenOrder {
            created_at: self.created_at,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            market: self
                .market
                .ok_or_else(|| BuildError::missing_field("market"))?,
            order_type: self
                .order_type
                .ok_or_else(|| BuildError::missing_field("order_type"))?,
            original_size: self
                .original_size
                .ok_or_else(|| BuildError::missing_field("original_size"))?,
            outcome: self
                .outcome
                .ok_or_else(|| BuildError::missing_field("outcome"))?,
            price: self
                .price
                .ok_or_else(|| BuildError::missing_field("price"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            size_matched: self
                .size_matched
                .ok_or_else(|| BuildError::missing_field("size_matched"))?,
            size_remaining: self
                .size_remaining
                .ok_or_else(|| BuildError::missing_field("size_remaining"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            token_id: self
                .token_id
                .ok_or_else(|| BuildError::missing_field("token_id"))?,
        })
    }
}
