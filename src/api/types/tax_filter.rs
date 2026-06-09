pub use crate::prelude::*;

/// Token tax/fee limits. Values are percentages (0-100).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TaxFilter {
    /// Maximum allowed buy tax percentage.
    #[serde(rename = "maxBuyTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_buy_tax: Option<f64>,
    /// Maximum allowed sell tax percentage.
    #[serde(rename = "maxSellTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_sell_tax: Option<f64>,
    /// Maximum allowed transfer tax percentage.
    #[serde(rename = "maxTransferTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_transfer_tax: Option<f64>,
}

impl TaxFilter {
    pub fn builder() -> TaxFilterBuilder {
        <TaxFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaxFilterBuilder {
    max_buy_tax: Option<f64>,
    max_sell_tax: Option<f64>,
    max_transfer_tax: Option<f64>,
}

impl TaxFilterBuilder {
    pub fn max_buy_tax(mut self, value: f64) -> Self {
        self.max_buy_tax = Some(value);
        self
    }

    pub fn max_sell_tax(mut self, value: f64) -> Self {
        self.max_sell_tax = Some(value);
        self
    }

    pub fn max_transfer_tax(mut self, value: f64) -> Self {
        self.max_transfer_tax = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TaxFilter`].
    pub fn build(self) -> Result<TaxFilter, BuildError> {
        Ok(TaxFilter {
            max_buy_tax: self.max_buy_tax,
            max_sell_tax: self.max_sell_tax,
            max_transfer_tax: self.max_transfer_tax,
        })
    }
}
