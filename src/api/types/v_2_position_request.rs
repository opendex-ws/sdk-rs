pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct V2PositionRequest {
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defender: Option<V2DefenderSettings>,
    #[serde(rename = "maxBuyFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_buy_fee: Option<HumanPercent>,
    #[serde(rename = "maxSellFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_sell_fee: Option<HumanPercent>,
    #[serde(rename = "sellGasLimit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas_limit: Option<U256>,
    #[serde(rename = "sellGasPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas_price: Option<U256>,
    #[serde(rename = "sellGasPriceType")]
    pub sell_gas_price_type: GasPriceType,
    #[serde(rename = "sellTargets")]
    #[serde(default)]
    pub sell_targets: Vec<V2SellTargetType>,
    #[serde(rename = "slippageBuy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slippage_buy: Option<HumanPercent>,
    #[serde(rename = "slippageSell")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slippage_sell: Option<HumanPercent>,
    #[serde(rename = "stopLoss")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss: Option<V2StopLossType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<i64>,
    #[serde(rename = "transactionTransport")]
    pub transaction_transport: TransactionTransport,
}

impl V2PositionRequest {
    pub fn builder() -> V2PositionRequestBuilder {
        <V2PositionRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V2PositionRequestBuilder {
    auto_slippage: Option<bool>,
    block_delay: Option<i64>,
    buy_at: Option<V2BuyAtType>,
    buy_gas_limit: Option<U256>,
    buy_gas_price: Option<U256>,
    buy_gas_price_type: Option<GasPriceType>,
    defender: Option<V2DefenderSettings>,
    max_buy_fee: Option<HumanPercent>,
    max_sell_fee: Option<HumanPercent>,
    sell_gas_limit: Option<U256>,
    sell_gas_price: Option<U256>,
    sell_gas_price_type: Option<GasPriceType>,
    sell_targets: Option<Vec<V2SellTargetType>>,
    slippage_buy: Option<HumanPercent>,
    slippage_sell: Option<HumanPercent>,
    stop_loss: Option<V2StopLossType>,
    timeout: Option<i64>,
    transaction_transport: Option<TransactionTransport>,
}

impl V2PositionRequestBuilder {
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

    pub fn defender(mut self, value: V2DefenderSettings) -> Self {
        self.defender = Some(value);
        self
    }

    pub fn max_buy_fee(mut self, value: HumanPercent) -> Self {
        self.max_buy_fee = Some(value);
        self
    }

    pub fn max_sell_fee(mut self, value: HumanPercent) -> Self {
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

    pub fn sell_targets(mut self, value: Vec<V2SellTargetType>) -> Self {
        self.sell_targets = Some(value);
        self
    }

    pub fn slippage_buy(mut self, value: HumanPercent) -> Self {
        self.slippage_buy = Some(value);
        self
    }

    pub fn slippage_sell(mut self, value: HumanPercent) -> Self {
        self.slippage_sell = Some(value);
        self
    }

    pub fn stop_loss(mut self, value: V2StopLossType) -> Self {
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

    /// Consumes the builder and constructs a [`V2PositionRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_gas_price_type`](V2PositionRequestBuilder::buy_gas_price_type)
    /// - [`sell_gas_price_type`](V2PositionRequestBuilder::sell_gas_price_type)
    /// - [`sell_targets`](V2PositionRequestBuilder::sell_targets)
    /// - [`transaction_transport`](V2PositionRequestBuilder::transaction_transport)
    pub fn build(self) -> Result<V2PositionRequest, BuildError> {
        Ok(V2PositionRequest {
            auto_slippage: self.auto_slippage,
            block_delay: self.block_delay,
            buy_at: self.buy_at,
            buy_gas_limit: self.buy_gas_limit,
            buy_gas_price: self.buy_gas_price,
            buy_gas_price_type: self
                .buy_gas_price_type
                .ok_or_else(|| BuildError::missing_field("buy_gas_price_type"))?,
            defender: self.defender,
            max_buy_fee: self.max_buy_fee,
            max_sell_fee: self.max_sell_fee,
            sell_gas_limit: self.sell_gas_limit,
            sell_gas_price: self.sell_gas_price,
            sell_gas_price_type: self
                .sell_gas_price_type
                .ok_or_else(|| BuildError::missing_field("sell_gas_price_type"))?,
            sell_targets: self
                .sell_targets
                .ok_or_else(|| BuildError::missing_field("sell_targets"))?,
            slippage_buy: self.slippage_buy,
            slippage_sell: self.slippage_sell,
            stop_loss: self.stop_loss,
            timeout: self.timeout,
            transaction_transport: self
                .transaction_transport
                .ok_or_else(|| BuildError::missing_field("transaction_transport"))?,
        })
    }
}
