pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ChainPrioritySettingsResponse {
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
    #[serde(rename = "transactionTransport")]
    pub transaction_transport: TransactionTransport,
}

impl ChainPrioritySettingsResponse {
    pub fn builder() -> ChainPrioritySettingsResponseBuilder {
        <ChainPrioritySettingsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChainPrioritySettingsResponseBuilder {
    buy_gas_limit: Option<U256>,
    buy_gas_price: Option<U256>,
    buy_gas_price_type: Option<GasPriceType>,
    buy_slippage: Option<StringEncodedDecimal>,
    sell_gas_limit: Option<U256>,
    sell_gas_price: Option<U256>,
    sell_gas_price_type: Option<GasPriceType>,
    sell_slippage: Option<StringEncodedDecimal>,
    transaction_transport: Option<TransactionTransport>,
}

impl ChainPrioritySettingsResponseBuilder {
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

    pub fn transaction_transport(mut self, value: TransactionTransport) -> Self {
        self.transaction_transport = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChainPrioritySettingsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_gas_price_type`](ChainPrioritySettingsResponseBuilder::buy_gas_price_type)
    /// - [`sell_gas_price_type`](ChainPrioritySettingsResponseBuilder::sell_gas_price_type)
    /// - [`transaction_transport`](ChainPrioritySettingsResponseBuilder::transaction_transport)
    pub fn build(self) -> Result<ChainPrioritySettingsResponse, BuildError> {
        Ok(ChainPrioritySettingsResponse {
            buy_gas_limit: self.buy_gas_limit,
            buy_gas_price: self.buy_gas_price,
            buy_gas_price_type: self
                .buy_gas_price_type
                .ok_or_else(|| BuildError::missing_field("buy_gas_price_type"))?,
            buy_slippage: self.buy_slippage,
            sell_gas_limit: self.sell_gas_limit,
            sell_gas_price: self.sell_gas_price,
            sell_gas_price_type: self
                .sell_gas_price_type
                .ok_or_else(|| BuildError::missing_field("sell_gas_price_type"))?,
            sell_slippage: self.sell_slippage,
            transaction_transport: self
                .transaction_transport
                .ok_or_else(|| BuildError::missing_field("transaction_transport"))?,
        })
    }
}
