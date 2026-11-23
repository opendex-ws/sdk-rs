pub use crate::prelude::*;

/// Optional inclusive activity filters for one time window: buy, sell, and total transaction counts; trading volume in USD; and signed price change in percentage points.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenActivityWindowFilter {
    /// Range for the number of buys over the window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buys: Option<TokenActivityWindowFilterBuys>,
    /// Range for the price change over the window. Bounds may be negative.
    #[serde(rename = "priceChangePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_change_pct: Option<TokenActivityWindowFilterPriceChangePct>,
    /// Range for the number of sells over the window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sells: Option<TokenActivityWindowFilterSells>,
    /// Keep only tokens whose total fees over the window fall in this range, in USD.
    #[serde(rename = "totalFeesUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_fees_usd: Option<TokenActivityWindowFilterTotalFeesUsd>,
    /// Range for buys plus sells over the window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<TokenActivityWindowFilterTransactions>,
    /// Range for trading volume in USD over the window.
    #[serde(rename = "volumeUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume_usd: Option<TokenActivityWindowFilterVolumeUsd>,
}

impl TokenActivityWindowFilter {
    pub fn builder() -> TokenActivityWindowFilterBuilder {
        <TokenActivityWindowFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenActivityWindowFilterBuilder {
    buys: Option<TokenActivityWindowFilterBuys>,
    price_change_pct: Option<TokenActivityWindowFilterPriceChangePct>,
    sells: Option<TokenActivityWindowFilterSells>,
    total_fees_usd: Option<TokenActivityWindowFilterTotalFeesUsd>,
    transactions: Option<TokenActivityWindowFilterTransactions>,
    volume_usd: Option<TokenActivityWindowFilterVolumeUsd>,
}

impl TokenActivityWindowFilterBuilder {
    pub fn buys(mut self, value: TokenActivityWindowFilterBuys) -> Self {
        self.buys = Some(value);
        self
    }

    pub fn price_change_pct(mut self, value: TokenActivityWindowFilterPriceChangePct) -> Self {
        self.price_change_pct = Some(value);
        self
    }

    pub fn sells(mut self, value: TokenActivityWindowFilterSells) -> Self {
        self.sells = Some(value);
        self
    }

    pub fn total_fees_usd(mut self, value: TokenActivityWindowFilterTotalFeesUsd) -> Self {
        self.total_fees_usd = Some(value);
        self
    }

    pub fn transactions(mut self, value: TokenActivityWindowFilterTransactions) -> Self {
        self.transactions = Some(value);
        self
    }

    pub fn volume_usd(mut self, value: TokenActivityWindowFilterVolumeUsd) -> Self {
        self.volume_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenActivityWindowFilter`].
    pub fn build(self) -> Result<TokenActivityWindowFilter, BuildError> {
        Ok(TokenActivityWindowFilter {
            buys: self.buys,
            price_change_pct: self.price_change_pct,
            sells: self.sells,
            total_fees_usd: self.total_fees_usd,
            transactions: self.transactions,
            volume_usd: self.volume_usd,
        })
    }
}
