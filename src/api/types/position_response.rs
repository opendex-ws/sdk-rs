pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PositionResponse {
    #[serde(rename = "autoSlippage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_slippage: Option<bool>,
    #[serde(rename = "blockDelay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_delay: Option<i64>,
    #[serde(rename = "buyAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_at: Option<V2BuyAtType>,
    #[serde(rename = "buyGasLimit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas_limit: Option<U256>,
    #[serde(rename = "buyGasPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas_price: Option<U256>,
    #[serde(rename = "buyGasPriceType")]
    pub buy_gas_price_type: GasPriceType,
    #[serde(rename = "buySlippage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_slippage: Option<StringEncodedDecimal>,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "isDefender")]
    #[serde(default)]
    pub is_defender: bool,
    #[serde(rename = "maxBuyFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_buy_fee: Option<StringEncodedDecimal>,
    #[serde(rename = "maxSellFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_sell_fee: Option<StringEncodedDecimal>,
    #[serde(rename = "sellGasLimit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas_limit: Option<U256>,
    #[serde(rename = "sellGasPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas_price: Option<U256>,
    #[serde(rename = "sellGasPriceType")]
    pub sell_gas_price_type: GasPriceType,
    #[serde(rename = "sellSlippage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_slippage: Option<StringEncodedDecimal>,
    #[serde(rename = "sellTargets")]
    #[serde(default)]
    pub sell_targets: Vec<SellTargetResponse>,
    #[serde(rename = "stopLoss")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss: Option<StopLossResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<i64>,
    #[serde(rename = "transactionTransport")]
    pub transaction_transport: TransactionTransport,
}

impl PositionResponse {
    pub fn builder() -> PositionResponseBuilder {
        <PositionResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PositionResponseBuilder {
    auto_slippage: Option<bool>,
    block_delay: Option<i64>,
    buy_at: Option<V2BuyAtType>,
    buy_gas_limit: Option<U256>,
    buy_gas_price: Option<U256>,
    buy_gas_price_type: Option<GasPriceType>,
    buy_slippage: Option<StringEncodedDecimal>,
    id: Option<String>,
    is_defender: Option<bool>,
    max_buy_fee: Option<StringEncodedDecimal>,
    max_sell_fee: Option<StringEncodedDecimal>,
    sell_gas_limit: Option<U256>,
    sell_gas_price: Option<U256>,
    sell_gas_price_type: Option<GasPriceType>,
    sell_slippage: Option<StringEncodedDecimal>,
    sell_targets: Option<Vec<SellTargetResponse>>,
    stop_loss: Option<StopLossResponse>,
    timeout: Option<i64>,
    transaction_transport: Option<TransactionTransport>,
}

impl PositionResponseBuilder {
    pub fn auto_slippage(mut self, value: bool) -> Self {
        self.auto_slippage = Some(value);
        self
    }

    pub fn block_delay(mut self, value: i64) -> Self {
        self.block_delay = Some(value);
        self
    }

    pub fn buy_at(mut self, value: V2BuyAtType) -> Self {
        self.buy_at = Some(value);
        self
    }

    pub fn buy_gas_limit(mut self, value: U256) -> Self {
        self.buy_gas_limit = Some(value);
        self
    }

    pub fn buy_gas_price(mut self, value: U256) -> Self {
        self.buy_gas_price = Some(value);
        self
    }

    pub fn buy_gas_price_type(mut self, value: GasPriceType) -> Self {
        self.buy_gas_price_type = Some(value);
        self
    }

    pub fn buy_slippage(mut self, value: StringEncodedDecimal) -> Self {
        self.buy_slippage = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_defender(mut self, value: bool) -> Self {
        self.is_defender = Some(value);
        self
    }

    pub fn max_buy_fee(mut self, value: StringEncodedDecimal) -> Self {
        self.max_buy_fee = Some(value);
        self
    }

    pub fn max_sell_fee(mut self, value: StringEncodedDecimal) -> Self {
        self.max_sell_fee = Some(value);
        self
    }

    pub fn sell_gas_limit(mut self, value: U256) -> Self {
        self.sell_gas_limit = Some(value);
        self
    }

    pub fn sell_gas_price(mut self, value: U256) -> Self {
        self.sell_gas_price = Some(value);
        self
    }

    pub fn sell_gas_price_type(mut self, value: GasPriceType) -> Self {
        self.sell_gas_price_type = Some(value);
        self
    }

    pub fn sell_slippage(mut self, value: StringEncodedDecimal) -> Self {
        self.sell_slippage = Some(value);
        self
    }

    pub fn sell_targets(mut self, value: Vec<SellTargetResponse>) -> Self {
        self.sell_targets = Some(value);
        self
    }

    pub fn stop_loss(mut self, value: StopLossResponse) -> Self {
        self.stop_loss = Some(value);
        self
    }

    pub fn timeout(mut self, value: i64) -> Self {
        self.timeout = Some(value);
        self
    }

    pub fn transaction_transport(mut self, value: TransactionTransport) -> Self {
        self.transaction_transport = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PositionResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_gas_price_type`](PositionResponseBuilder::buy_gas_price_type)
    /// - [`id`](PositionResponseBuilder::id)
    /// - [`is_defender`](PositionResponseBuilder::is_defender)
    /// - [`sell_gas_price_type`](PositionResponseBuilder::sell_gas_price_type)
    /// - [`sell_targets`](PositionResponseBuilder::sell_targets)
    /// - [`transaction_transport`](PositionResponseBuilder::transaction_transport)
    pub fn build(self) -> Result<PositionResponse, BuildError> {
        Ok(PositionResponse {
            auto_slippage: self.auto_slippage,
            block_delay: self.block_delay,
            buy_at: self.buy_at,
            buy_gas_limit: self.buy_gas_limit,
            buy_gas_price: self.buy_gas_price,
            buy_gas_price_type: self
                .buy_gas_price_type
                .ok_or_else(|| BuildError::missing_field("buy_gas_price_type"))?,
            buy_slippage: self.buy_slippage,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_defender: self
                .is_defender
                .ok_or_else(|| BuildError::missing_field("is_defender"))?,
            max_buy_fee: self.max_buy_fee,
            max_sell_fee: self.max_sell_fee,
            sell_gas_limit: self.sell_gas_limit,
            sell_gas_price: self.sell_gas_price,
            sell_gas_price_type: self
                .sell_gas_price_type
                .ok_or_else(|| BuildError::missing_field("sell_gas_price_type"))?,
            sell_slippage: self.sell_slippage,
            sell_targets: self
                .sell_targets
                .ok_or_else(|| BuildError::missing_field("sell_targets"))?,
            stop_loss: self.stop_loss,
            timeout: self.timeout,
            transaction_transport: self
                .transaction_transport
                .ok_or_else(|| BuildError::missing_field("transaction_transport"))?,
        })
    }
}
