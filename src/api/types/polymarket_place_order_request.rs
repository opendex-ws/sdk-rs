pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PolymarketPlaceOrderRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// Must be the user's deposit wallet if sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deposit_wallet: Option<String>,
    /// Unix seconds. Required for `GTD`, at least 60 s ahead; omit for other types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration: Option<i64>,
    /// Market condition ID.
    pub market: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_kind: Option<String>,
    /// `GTC`, `GTD`, `FOK`, or `FAK` (`IOC` and `MARKET` mean `FAK`, `LIMIT` means `GTC`).
    /// Default `GTC` when `order_kind` is `limit`, else `FAK`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_type: Option<String>,
    /// Default `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_only: Option<bool>,
    /// number, `0 < price < 1`, on the market's tick size.
    #[serde(with = "crate::core::number_serializers")]
    pub price: f64,
    pub side: PolymarketOrderSide,
    /// Shares, at least the market's minimum order size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    /// Outcome token ID.
    pub token_id: String,
}

impl PolymarketPlaceOrderRequest {
    pub fn builder() -> PolymarketPlaceOrderRequestBuilder {
        <PolymarketPlaceOrderRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketPlaceOrderRequestBuilder {
    amount: Option<f64>,
    deposit_wallet: Option<String>,
    expiration: Option<i64>,
    market: Option<String>,
    order_kind: Option<String>,
    order_type: Option<String>,
    post_only: Option<bool>,
    price: Option<f64>,
    side: Option<PolymarketOrderSide>,
    size: Option<f64>,
    token_id: Option<String>,
}

impl PolymarketPlaceOrderRequestBuilder {
    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn deposit_wallet(mut self, value: impl Into<String>) -> Self {
        self.deposit_wallet = Some(value.into());
        self
    }

    pub fn expiration(mut self, value: i64) -> Self {
        self.expiration = Some(value);
        self
    }

    pub fn market(mut self, value: impl Into<String>) -> Self {
        self.market = Some(value.into());
        self
    }

    pub fn order_kind(mut self, value: impl Into<String>) -> Self {
        self.order_kind = Some(value.into());
        self
    }

    pub fn order_type(mut self, value: impl Into<String>) -> Self {
        self.order_type = Some(value.into());
        self
    }

    pub fn post_only(mut self, value: bool) -> Self {
        self.post_only = Some(value);
        self
    }

    pub fn price(mut self, value: f64) -> Self {
        self.price = Some(value);
        self
    }

    pub fn side(mut self, value: PolymarketOrderSide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn size(mut self, value: f64) -> Self {
        self.size = Some(value);
        self
    }

    pub fn token_id(mut self, value: impl Into<String>) -> Self {
        self.token_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketPlaceOrderRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`market`](PolymarketPlaceOrderRequestBuilder::market)
    /// - [`price`](PolymarketPlaceOrderRequestBuilder::price)
    /// - [`side`](PolymarketPlaceOrderRequestBuilder::side)
    /// - [`token_id`](PolymarketPlaceOrderRequestBuilder::token_id)
    pub fn build(self) -> Result<PolymarketPlaceOrderRequest, BuildError> {
        Ok(PolymarketPlaceOrderRequest {
            amount: self.amount,
            deposit_wallet: self.deposit_wallet,
            expiration: self.expiration,
            market: self
                .market
                .ok_or_else(|| BuildError::missing_field("market"))?,
            order_kind: self.order_kind,
            order_type: self.order_type,
            post_only: self.post_only,
            price: self
                .price
                .ok_or_else(|| BuildError::missing_field("price"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            size: self.size,
            token_id: self
                .token_id
                .ok_or_else(|| BuildError::missing_field("token_id"))?,
        })
    }
}
