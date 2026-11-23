pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WithdrawalCurrency {
    pub address: String,
    pub decimals: i64,
    #[serde(rename = "isNative")]
    pub is_native: bool,
    pub symbol: String,
}

impl WithdrawalCurrency {
    pub fn builder() -> WithdrawalCurrencyBuilder {
        <WithdrawalCurrencyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WithdrawalCurrencyBuilder {
    address: Option<String>,
    decimals: Option<i64>,
    is_native: Option<bool>,
    symbol: Option<String>,
}

impl WithdrawalCurrencyBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn decimals(mut self, value: i64) -> Self {
        self.decimals = Some(value);
        self
    }

    pub fn is_native(mut self, value: bool) -> Self {
        self.is_native = Some(value);
        self
    }

    pub fn symbol(mut self, value: impl Into<String>) -> Self {
        self.symbol = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WithdrawalCurrency`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](WithdrawalCurrencyBuilder::address)
    /// - [`decimals`](WithdrawalCurrencyBuilder::decimals)
    /// - [`is_native`](WithdrawalCurrencyBuilder::is_native)
    /// - [`symbol`](WithdrawalCurrencyBuilder::symbol)
    pub fn build(self) -> Result<WithdrawalCurrency, BuildError> {
        Ok(WithdrawalCurrency {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            decimals: self
                .decimals
                .ok_or_else(|| BuildError::missing_field("decimals"))?,
            is_native: self
                .is_native
                .ok_or_else(|| BuildError::missing_field("is_native"))?,
            symbol: self
                .symbol
                .ok_or_else(|| BuildError::missing_field("symbol"))?,
        })
    }
}
