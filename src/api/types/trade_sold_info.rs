pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeSoldInfo {
    #[serde(rename = "amountTokenSoldFormatted")]
    #[serde(default)]
    pub amount_token_sold_formatted: StringEncodedDecimal,
    #[serde(rename = "totalFeesPeg")]
    #[serde(default)]
    pub total_fees_peg: StringEncodedDecimal,
    #[serde(rename = "valueSoldPeg")]
    #[serde(default)]
    pub value_sold_peg: StringEncodedDecimal,
}

impl TradeSoldInfo {
    pub fn builder() -> TradeSoldInfoBuilder {
        <TradeSoldInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeSoldInfoBuilder {
    amount_token_sold_formatted: Option<StringEncodedDecimal>,
    total_fees_peg: Option<StringEncodedDecimal>,
    value_sold_peg: Option<StringEncodedDecimal>,
}

impl TradeSoldInfoBuilder {
    pub fn amount_token_sold_formatted(mut self, value: StringEncodedDecimal) -> Self {
        self.amount_token_sold_formatted = Some(value);
        self
    }

    pub fn total_fees_peg(mut self, value: StringEncodedDecimal) -> Self {
        self.total_fees_peg = Some(value);
        self
    }

    pub fn value_sold_peg(mut self, value: StringEncodedDecimal) -> Self {
        self.value_sold_peg = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeSoldInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_token_sold_formatted`](TradeSoldInfoBuilder::amount_token_sold_formatted)
    /// - [`total_fees_peg`](TradeSoldInfoBuilder::total_fees_peg)
    /// - [`value_sold_peg`](TradeSoldInfoBuilder::value_sold_peg)
    pub fn build(self) -> Result<TradeSoldInfo, BuildError> {
        Ok(TradeSoldInfo {
            amount_token_sold_formatted: self
                .amount_token_sold_formatted
                .ok_or_else(|| BuildError::missing_field("amount_token_sold_formatted"))?,
            total_fees_peg: self
                .total_fees_peg
                .ok_or_else(|| BuildError::missing_field("total_fees_peg"))?,
            value_sold_peg: self
                .value_sold_peg
                .ok_or_else(|| BuildError::missing_field("value_sold_peg"))?,
        })
    }
}
