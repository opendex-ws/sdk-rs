pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WsScannerActivityWindow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buys: Option<i64>,
    #[serde(rename = "priceChangePercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_change_percent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sells: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<String>,
}

impl WsScannerActivityWindow {
    pub fn builder() -> WsScannerActivityWindowBuilder {
        <WsScannerActivityWindowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsScannerActivityWindowBuilder {
    buys: Option<i64>,
    price_change_percent: Option<String>,
    sells: Option<i64>,
    transactions: Option<i64>,
    volume: Option<String>,
}

impl WsScannerActivityWindowBuilder {
    pub fn buys(mut self, value: i64) -> Self {
        self.buys = Some(value);
        self
    }

    pub fn price_change_percent(mut self, value: impl Into<String>) -> Self {
        self.price_change_percent = Some(value.into());
        self
    }

    pub fn sells(mut self, value: i64) -> Self {
        self.sells = Some(value);
        self
    }

    pub fn transactions(mut self, value: i64) -> Self {
        self.transactions = Some(value);
        self
    }

    pub fn volume(mut self, value: impl Into<String>) -> Self {
        self.volume = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsScannerActivityWindow`].
    pub fn build(self) -> Result<WsScannerActivityWindow, BuildError> {
        Ok(WsScannerActivityWindow {
            buys: self.buys,
            price_change_percent: self.price_change_percent,
            sells: self.sells,
            transactions: self.transactions,
            volume: self.volume,
        })
    }
}
