pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeBoughtInfo {
    #[serde(rename = "amountTokenBoughtFormatted")]
    #[serde(default)]
    pub amount_token_bought_formatted: StringEncodedDecimal,
    #[serde(rename = "buyCostPeg")]
    #[serde(default)]
    pub buy_cost_peg: StringEncodedDecimal,
    #[serde(rename = "pegUsdRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peg_usd_rate: Option<StringEncodedDecimal>,
    #[serde(rename = "totalFeesPeg")]
    #[serde(default)]
    pub total_fees_peg: StringEncodedDecimal,
}

impl TradeBoughtInfo {
    pub fn builder() -> TradeBoughtInfoBuilder {
        <TradeBoughtInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeBoughtInfoBuilder {
    amount_token_bought_formatted: Option<StringEncodedDecimal>,
    buy_cost_peg: Option<StringEncodedDecimal>,
    peg_usd_rate: Option<StringEncodedDecimal>,
    total_fees_peg: Option<StringEncodedDecimal>,
}

impl TradeBoughtInfoBuilder {
    pub fn amount_token_bought_formatted(mut self, value: StringEncodedDecimal) -> Self {
        self.amount_token_bought_formatted = Some(value);
        self
    }

    pub fn buy_cost_peg(mut self, value: StringEncodedDecimal) -> Self {
        self.buy_cost_peg = Some(value);
        self
    }

    pub fn peg_usd_rate(mut self, value: StringEncodedDecimal) -> Self {
        self.peg_usd_rate = Some(value);
        self
    }

    pub fn total_fees_peg(mut self, value: StringEncodedDecimal) -> Self {
        self.total_fees_peg = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeBoughtInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_token_bought_formatted`](TradeBoughtInfoBuilder::amount_token_bought_formatted)
    /// - [`buy_cost_peg`](TradeBoughtInfoBuilder::buy_cost_peg)
    /// - [`total_fees_peg`](TradeBoughtInfoBuilder::total_fees_peg)
    pub fn build(self) -> Result<TradeBoughtInfo, BuildError> {
        Ok(TradeBoughtInfo {
            amount_token_bought_formatted: self
                .amount_token_bought_formatted
                .ok_or_else(|| BuildError::missing_field("amount_token_bought_formatted"))?,
            buy_cost_peg: self
                .buy_cost_peg
                .ok_or_else(|| BuildError::missing_field("buy_cost_peg"))?,
            peg_usd_rate: self.peg_usd_rate,
            total_fees_peg: self
                .total_fees_peg
                .ok_or_else(|| BuildError::missing_field("total_fees_peg"))?,
        })
    }
}
