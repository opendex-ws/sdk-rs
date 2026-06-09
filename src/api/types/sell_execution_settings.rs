pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SellExecutionSettings {
    #[serde(rename = "autoSlippage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_slippage: Option<bool>,
    #[serde(rename = "maxSellFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_sell_fee: Option<HumanPercent>,
    #[serde(rename = "sellGasLimit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas_limit: Option<StringEncodedDecimal>,
    #[serde(rename = "sellGasPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas_price: Option<StringEncodedDecimal>,
    #[serde(rename = "sellGasPriceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_gas_price_type: Option<GasPriceType>,
    #[serde(rename = "slippageSell")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slippage_sell: Option<HumanPercent>,
    #[serde(rename = "transactionTransport")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_transport: Option<TransactionTransport>,
}

impl SellExecutionSettings {
    pub fn builder() -> SellExecutionSettingsBuilder {
        <SellExecutionSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SellExecutionSettingsBuilder {
    auto_slippage: Option<bool>,
    max_sell_fee: Option<HumanPercent>,
    sell_gas_limit: Option<StringEncodedDecimal>,
    sell_gas_price: Option<StringEncodedDecimal>,
    sell_gas_price_type: Option<GasPriceType>,
    slippage_sell: Option<HumanPercent>,
    transaction_transport: Option<TransactionTransport>,
}

impl SellExecutionSettingsBuilder {
    pub fn auto_slippage(mut self, value: bool) -> Self {
        self.auto_slippage = Some(value);
        self
    }

    pub fn max_sell_fee(mut self, value: HumanPercent) -> Self {
        self.max_sell_fee = Some(value);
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

    pub fn slippage_sell(mut self, value: HumanPercent) -> Self {
        self.slippage_sell = Some(value);
        self
    }

    pub fn transaction_transport(mut self, value: TransactionTransport) -> Self {
        self.transaction_transport = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SellExecutionSettings`].
    pub fn build(self) -> Result<SellExecutionSettings, BuildError> {
        Ok(SellExecutionSettings {
            auto_slippage: self.auto_slippage,
            max_sell_fee: self.max_sell_fee,
            sell_gas_limit: self.sell_gas_limit,
            sell_gas_price: self.sell_gas_price,
            sell_gas_price_type: self.sell_gas_price_type,
            slippage_sell: self.slippage_sell,
            transaction_transport: self.transaction_transport,
        })
    }
}
