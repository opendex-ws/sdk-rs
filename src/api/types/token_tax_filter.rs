pub use crate::prelude::*;

/// Optional inclusive percentage-point ranges for a token’s buy, sell, and transfer taxes. Omit a range, set it to `null`, or provide an empty range object to leave that tax unconstrained.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenTaxFilter {
    /// Range for the token's buy tax. A token with no buy-tax data never matches a supplied bound.
    #[serde(rename = "buyTaxPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buy_tax_pct: Option<TokenTaxFilterBuyTaxPct>,
    /// Range for the token's sell tax. A token with no sell-tax data never matches a supplied bound.
    #[serde(rename = "sellTaxPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_tax_pct: Option<TokenTaxFilterSellTaxPct>,
    /// Range for the token's transfer tax. A token with no transfer-tax data never matches a supplied bound.
    #[serde(rename = "transferTaxPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_tax_pct: Option<TokenTaxFilterTransferTaxPct>,
}

impl TokenTaxFilter {
    pub fn builder() -> TokenTaxFilterBuilder {
        <TokenTaxFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenTaxFilterBuilder {
    buy_tax_pct: Option<TokenTaxFilterBuyTaxPct>,
    sell_tax_pct: Option<TokenTaxFilterSellTaxPct>,
    transfer_tax_pct: Option<TokenTaxFilterTransferTaxPct>,
}

impl TokenTaxFilterBuilder {
    pub fn buy_tax_pct(mut self, value: TokenTaxFilterBuyTaxPct) -> Self {
        self.buy_tax_pct = Some(value);
        self
    }

    pub fn sell_tax_pct(mut self, value: TokenTaxFilterSellTaxPct) -> Self {
        self.sell_tax_pct = Some(value);
        self
    }

    pub fn transfer_tax_pct(mut self, value: TokenTaxFilterTransferTaxPct) -> Self {
        self.transfer_tax_pct = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenTaxFilter`].
    pub fn build(self) -> Result<TokenTaxFilter, BuildError> {
        Ok(TokenTaxFilter {
            buy_tax_pct: self.buy_tax_pct,
            sell_tax_pct: self.sell_tax_pct,
            transfer_tax_pct: self.transfer_tax_pct,
        })
    }
}
