pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct V2TradeConfig {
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas_price_type: Option<GasPriceType>,
    #[serde(rename = "buyValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_value: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defender: Option<V2DefenderConfig>,
    #[serde(rename = "isDefender")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_defender: Option<bool>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas_price_type: Option<GasPriceType>,
    #[serde(rename = "sellTargets")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_targets: Option<Vec<V2SellTargetType>>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_transport: Option<TransactionTransport>,
}

impl V2TradeConfig {
    pub fn builder() -> V2TradeConfigBuilder {
        <V2TradeConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V2TradeConfigBuilder {
    auto_slippage: Option<bool>,
    block_delay: Option<i64>,
    buy_at: Option<V2BuyAtType>,
    buy_gas_limit: Option<U256>,
    buy_gas_price: Option<U256>,
    buy_gas_price_type: Option<GasPriceType>,
    buy_value: Option<i64>,
    defender: Option<V2DefenderConfig>,
    is_defender: Option<bool>,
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

impl V2TradeConfigBuilder {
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

    pub fn buy_value(mut self, value: i64) -> Self {
        self.buy_value = Some(value);
        self
    }

    pub fn defender(mut self, value: V2DefenderConfig) -> Self {
        self.defender = Some(value);
        self
    }

    pub fn is_defender(mut self, value: bool) -> Self {
        self.is_defender = Some(value);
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

    /// Consumes the builder and constructs a [`V2TradeConfig`].
    pub fn build(self) -> Result<V2TradeConfig, BuildError> {
        Ok(V2TradeConfig {
            auto_slippage: self.auto_slippage,
            block_delay: self.block_delay,
            buy_at: self.buy_at,
            buy_gas_limit: self.buy_gas_limit,
            buy_gas_price: self.buy_gas_price,
            buy_gas_price_type: self.buy_gas_price_type,
            buy_value: self.buy_value,
            defender: self.defender,
            is_defender: self.is_defender,
            max_buy_fee: self.max_buy_fee,
            max_sell_fee: self.max_sell_fee,
            sell_gas_limit: self.sell_gas_limit,
            sell_gas_price: self.sell_gas_price,
            sell_gas_price_type: self.sell_gas_price_type,
            sell_targets: self.sell_targets,
            slippage_buy: self.slippage_buy,
            slippage_sell: self.slippage_sell,
            stop_loss: self.stop_loss,
            timeout: self.timeout,
            transaction_transport: self.transaction_transport,
        })
    }
}
