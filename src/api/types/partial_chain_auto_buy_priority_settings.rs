pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PartialChainAutoBuyPrioritySettings {
    #[serde(rename = "buyGasLimit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas_limit: Option<StringEncodedDecimal>,
    #[serde(rename = "buyGasPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas_price: Option<StringEncodedDecimal>,
    #[serde(rename = "buyGasPriceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_gas_price_type: Option<GasPriceType>,
    #[serde(rename = "buySlippage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_slippage: Option<HumanPercent>,
    #[serde(rename = "sellGasLimit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas_limit: Option<StringEncodedDecimal>,
    #[serde(rename = "sellGasPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas_price: Option<StringEncodedDecimal>,
    #[serde(rename = "sellGasPriceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas_price_type: Option<GasPriceType>,
    #[serde(rename = "sellSlippage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_slippage: Option<HumanPercent>,
    #[serde(rename = "transactionTransport")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_transport: Option<TransactionTransport>,
}

impl PartialChainAutoBuyPrioritySettings {
    pub fn builder() -> PartialChainAutoBuyPrioritySettingsBuilder {
        <PartialChainAutoBuyPrioritySettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartialChainAutoBuyPrioritySettingsBuilder {
    buy_gas_limit: Option<StringEncodedDecimal>,
    buy_gas_price: Option<StringEncodedDecimal>,
    buy_gas_price_type: Option<GasPriceType>,
    buy_slippage: Option<HumanPercent>,
    sell_gas_limit: Option<StringEncodedDecimal>,
    sell_gas_price: Option<StringEncodedDecimal>,
    sell_gas_price_type: Option<GasPriceType>,
    sell_slippage: Option<HumanPercent>,
    transaction_transport: Option<TransactionTransport>,
}

impl PartialChainAutoBuyPrioritySettingsBuilder {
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

    pub fn buy_slippage(mut self, value: HumanPercent) -> Self {
        self.buy_slippage = Some(value);
        self
    }

    pub fn sell_gas_limit(mut self, value: StringEncodedDecimal) -> Self {
        self.sell_gas_limit = Some(value);
        self
    }

    pub fn sell_gas_price(mut self, value: StringEncodedDecimal) -> Self {
        self.sell_gas_price = Some(value);
        self
    }

    pub fn sell_gas_price_type(mut self, value: GasPriceType) -> Self {
        self.sell_gas_price_type = Some(value);
        self
    }

    pub fn sell_slippage(mut self, value: HumanPercent) -> Self {
        self.sell_slippage = Some(value);
        self
    }

    pub fn transaction_transport(mut self, value: TransactionTransport) -> Self {
        self.transaction_transport = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PartialChainAutoBuyPrioritySettings`].
    pub fn build(self) -> Result<PartialChainAutoBuyPrioritySettings, BuildError> {
        Ok(PartialChainAutoBuyPrioritySettings {
            buy_gas_limit: self.buy_gas_limit,
            buy_gas_price: self.buy_gas_price,
            buy_gas_price_type: self.buy_gas_price_type,
            buy_slippage: self.buy_slippage,
            sell_gas_limit: self.sell_gas_limit,
            sell_gas_price: self.sell_gas_price,
            sell_gas_price_type: self.sell_gas_price_type,
            sell_slippage: self.sell_slippage,
            transaction_transport: self.transaction_transport,
        })
    }
}
