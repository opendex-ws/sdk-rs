pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct V2OrderSetting {
    #[serde(rename = "autoSlippage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_slippage: Option<bool>,
    #[serde(rename = "buyAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_at: Option<V2BuyAtType>,
    #[serde(rename = "buyGasLimit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas_limit: Option<StringEncodedDecimal>,
    #[serde(rename = "buyGasPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas_price: Option<StringEncodedDecimal>,
    #[serde(rename = "buyGasPriceType")]
    pub buy_gas_price_type: GasPriceType,
    #[serde(rename = "slippageBuy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slippage_buy: Option<HumanPercent>,
    #[serde(rename = "transactionTransport")]
    pub transaction_transport: TransactionTransport,
}

impl V2OrderSetting {
    pub fn builder() -> V2OrderSettingBuilder {
        <V2OrderSettingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V2OrderSettingBuilder {
    auto_slippage: Option<bool>,
    buy_at: Option<V2BuyAtType>,
    buy_gas_limit: Option<StringEncodedDecimal>,
    buy_gas_price: Option<StringEncodedDecimal>,
    buy_gas_price_type: Option<GasPriceType>,
    slippage_buy: Option<HumanPercent>,
    transaction_transport: Option<TransactionTransport>,
}

impl V2OrderSettingBuilder {
    pub fn auto_slippage(mut self, value: bool) -> Self {
        self.auto_slippage = Some(value);
        self
    }

    pub fn buy_at(mut self, value: V2BuyAtType) -> Self {
        self.buy_at = Some(value);
        self
    }

    pub fn buy_gas_limit(mut self, value: StringEncodedDecimal) -> Self {
        self.buy_gas_limit = Some(value);
        self
    }

    pub fn buy_gas_price(mut self, value: StringEncodedDecimal) -> Self {
        self.buy_gas_price = Some(value);
        self
    }

    pub fn buy_gas_price_type(mut self, value: GasPriceType) -> Self {
        self.buy_gas_price_type = Some(value);
        self
    }

    pub fn slippage_buy(mut self, value: HumanPercent) -> Self {
        self.slippage_buy = Some(value);
        self
    }

    pub fn transaction_transport(mut self, value: TransactionTransport) -> Self {
        self.transaction_transport = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`V2OrderSetting`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_gas_price_type`](V2OrderSettingBuilder::buy_gas_price_type)
    /// - [`transaction_transport`](V2OrderSettingBuilder::transaction_transport)
    pub fn build(self) -> Result<V2OrderSetting, BuildError> {
        Ok(V2OrderSetting {
            auto_slippage: self.auto_slippage,
            buy_at: self.buy_at,
            buy_gas_limit: self.buy_gas_limit,
            buy_gas_price: self.buy_gas_price,
            buy_gas_price_type: self
                .buy_gas_price_type
                .ok_or_else(|| BuildError::missing_field("buy_gas_price_type"))?,
            slippage_buy: self.slippage_buy,
            transaction_transport: self
                .transaction_transport
                .ok_or_else(|| BuildError::missing_field("transaction_transport"))?,
        })
    }
}
