pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TraderSerde {
    #[serde(rename = "absoluteTokenDelta")]
    #[serde(default)]
    pub absolute_token_delta: StringEncodedDecimal,
    #[serde(rename = "averageBuyUsdPrice")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub average_buy_usd_price: f64,
    #[serde(rename = "averageSellUsdPrice")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub average_sell_usd_price: f64,
    #[serde(rename = "boughtUsdValue")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub bought_usd_value: f64,
    #[serde(rename = "buyCount")]
    #[serde(default)]
    pub buy_count: i64,
    #[serde(rename = "sellCount")]
    #[serde(default)]
    pub sell_count: i64,
    #[serde(rename = "soldUsdValue")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub sold_usd_value: f64,
    #[serde(rename = "tokensBought")]
    #[serde(default)]
    pub tokens_bought: StringEncodedDecimal,
    #[serde(default)]
    pub trader: String,
}

impl TraderSerde {
    pub fn builder() -> TraderSerdeBuilder {
        <TraderSerdeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderSerdeBuilder {
    absolute_token_delta: Option<StringEncodedDecimal>,
    average_buy_usd_price: Option<f64>,
    average_sell_usd_price: Option<f64>,
    bought_usd_value: Option<f64>,
    buy_count: Option<i64>,
    sell_count: Option<i64>,
    sold_usd_value: Option<f64>,
    tokens_bought: Option<StringEncodedDecimal>,
    trader: Option<String>,
}

impl TraderSerdeBuilder {
    pub fn absolute_token_delta(mut self, value: StringEncodedDecimal) -> Self {
        self.absolute_token_delta = Some(value);
        self
    }

    pub fn average_buy_usd_price(mut self, value: f64) -> Self {
        self.average_buy_usd_price = Some(value);
        self
    }

    pub fn average_sell_usd_price(mut self, value: f64) -> Self {
        self.average_sell_usd_price = Some(value);
        self
    }

    pub fn bought_usd_value(mut self, value: f64) -> Self {
        self.bought_usd_value = Some(value);
        self
    }

    pub fn buy_count(mut self, value: i64) -> Self {
        self.buy_count = Some(value);
        self
    }

    pub fn sell_count(mut self, value: i64) -> Self {
        self.sell_count = Some(value);
        self
    }

    pub fn sold_usd_value(mut self, value: f64) -> Self {
        self.sold_usd_value = Some(value);
        self
    }

    pub fn tokens_bought(mut self, value: StringEncodedDecimal) -> Self {
        self.tokens_bought = Some(value);
        self
    }

    pub fn trader(mut self, value: impl Into<String>) -> Self {
        self.trader = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TraderSerde`].
    /// This method will fail if any of the following fields are not set:
    /// - [`absolute_token_delta`](TraderSerdeBuilder::absolute_token_delta)
    /// - [`average_buy_usd_price`](TraderSerdeBuilder::average_buy_usd_price)
    /// - [`average_sell_usd_price`](TraderSerdeBuilder::average_sell_usd_price)
    /// - [`bought_usd_value`](TraderSerdeBuilder::bought_usd_value)
    /// - [`buy_count`](TraderSerdeBuilder::buy_count)
    /// - [`sell_count`](TraderSerdeBuilder::sell_count)
    /// - [`sold_usd_value`](TraderSerdeBuilder::sold_usd_value)
    /// - [`tokens_bought`](TraderSerdeBuilder::tokens_bought)
    /// - [`trader`](TraderSerdeBuilder::trader)
    pub fn build(self) -> Result<TraderSerde, BuildError> {
        Ok(TraderSerde {
            absolute_token_delta: self
                .absolute_token_delta
                .ok_or_else(|| BuildError::missing_field("absolute_token_delta"))?,
            average_buy_usd_price: self
                .average_buy_usd_price
                .ok_or_else(|| BuildError::missing_field("average_buy_usd_price"))?,
            average_sell_usd_price: self
                .average_sell_usd_price
                .ok_or_else(|| BuildError::missing_field("average_sell_usd_price"))?,
            bought_usd_value: self
                .bought_usd_value
                .ok_or_else(|| BuildError::missing_field("bought_usd_value"))?,
            buy_count: self
                .buy_count
                .ok_or_else(|| BuildError::missing_field("buy_count"))?,
            sell_count: self
                .sell_count
                .ok_or_else(|| BuildError::missing_field("sell_count"))?,
            sold_usd_value: self
                .sold_usd_value
                .ok_or_else(|| BuildError::missing_field("sold_usd_value"))?,
            tokens_bought: self
                .tokens_bought
                .ok_or_else(|| BuildError::missing_field("tokens_bought"))?,
            trader: self
                .trader
                .ok_or_else(|| BuildError::missing_field("trader"))?,
        })
    }
}
