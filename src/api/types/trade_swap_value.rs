pub use crate::prelude::*;

/// Recorded value and market data for a confirmed executed swap, including the exchanged token quantity, token price, and market capitalization in the chain’s native currency and USD.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeSwapValue {
    /// Value of the swap, in native currency and USD.
    pub amount: TradeSwapAmount,
    /// Number of tokens exchanged. Rounded to two decimals, so finer amounts lose precision.
    #[serde(rename = "amountToken")]
    #[serde(with = "crate::core::number_serializers")]
    pub amount_token: f64,
    /// Market capitalization at the price the swap executed at.
    #[serde(rename = "marketCap")]
    pub market_cap: TradeSwapMarketCap,
    /// Price the swap executed at, in native currency and USD.
    pub price: TradeSwapPrice,
}

impl TradeSwapValue {
    pub fn builder() -> TradeSwapValueBuilder {
        <TradeSwapValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeSwapValueBuilder {
    amount: Option<TradeSwapAmount>,
    amount_token: Option<f64>,
    market_cap: Option<TradeSwapMarketCap>,
    price: Option<TradeSwapPrice>,
}

impl TradeSwapValueBuilder {
    pub fn amount(mut self, value: TradeSwapAmount) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn amount_token(mut self, value: f64) -> Self {
        self.amount_token = Some(value);
        self
    }

    pub fn market_cap(mut self, value: TradeSwapMarketCap) -> Self {
        self.market_cap = Some(value);
        self
    }

    pub fn price(mut self, value: TradeSwapPrice) -> Self {
        self.price = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeSwapValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](TradeSwapValueBuilder::amount)
    /// - [`amount_token`](TradeSwapValueBuilder::amount_token)
    /// - [`market_cap`](TradeSwapValueBuilder::market_cap)
    /// - [`price`](TradeSwapValueBuilder::price)
    pub fn build(self) -> Result<TradeSwapValue, BuildError> {
        Ok(TradeSwapValue {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            amount_token: self
                .amount_token
                .ok_or_else(|| BuildError::missing_field("amount_token"))?,
            market_cap: self
                .market_cap
                .ok_or_else(|| BuildError::missing_field("market_cap"))?,
            price: self
                .price
                .ok_or_else(|| BuildError::missing_field("price"))?,
        })
    }
}
