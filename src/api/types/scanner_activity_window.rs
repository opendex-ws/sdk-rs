pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerActivityWindow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buys: Option<i64>,
    #[serde(rename = "priceChangePercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_change_percent: Option<StringEncodedDecimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sells: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<StringEncodedDecimal>,
}

impl ScannerActivityWindow {
    pub fn builder() -> ScannerActivityWindowBuilder {
        <ScannerActivityWindowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerActivityWindowBuilder {
    buys: Option<i64>,
    price_change_percent: Option<StringEncodedDecimal>,
    sells: Option<i64>,
    transactions: Option<i64>,
    volume: Option<StringEncodedDecimal>,
}

impl ScannerActivityWindowBuilder {
    pub fn buys(mut self, value: i64) -> Self {
        self.buys = Some(value);
        self
    }

    pub fn price_change_percent(mut self, value: StringEncodedDecimal) -> Self {
        self.price_change_percent = Some(value);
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

    pub fn volume(mut self, value: StringEncodedDecimal) -> Self {
        self.volume = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerActivityWindow`].
    pub fn build(self) -> Result<ScannerActivityWindow, BuildError> {
        Ok(ScannerActivityWindow {
            buys: self.buys,
            price_change_percent: self.price_change_percent,
            sells: self.sells,
            transactions: self.transactions,
            volume: self.volume,
        })
    }
}
