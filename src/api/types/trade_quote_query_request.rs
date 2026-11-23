pub use crate::prelude::*;

/// Query parameters for trade_quote
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeQuoteQueryRequest {
    /// BUY spends `amount` to get the token. SELL spends `amount` of the token.
    pub side: TradeSide,
    /// BUY: in `amountType` units. SELL: in token units.
    pub amount: StringEncodedDecimal,
    /// Units of `amount` for a BUY. Defaults to `NATIVE`. SELL amounts are always in token units.
    #[serde(rename = "amountType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_type: Option<TradeQuoteAmountType>,
    /// What the user pays with (BUY) or is paid in (SELL). Defaults to `NATIVE`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<BuyWith>,
    /// Percentage: `1.0` = 1%. Sets `minAmountOut`.
    #[serde(rename = "slippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slippage_pct: Option<StringEncodedDecimal>,
}

impl TradeQuoteQueryRequest {
    pub fn builder() -> TradeQuoteQueryRequestBuilder {
        <TradeQuoteQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeQuoteQueryRequestBuilder {
    side: Option<TradeSide>,
    amount: Option<StringEncodedDecimal>,
    amount_type: Option<TradeQuoteAmountType>,
    currency: Option<BuyWith>,
    slippage_pct: Option<StringEncodedDecimal>,
}

impl TradeQuoteQueryRequestBuilder {
    pub fn side(mut self, value: TradeSide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn amount(mut self, value: StringEncodedDecimal) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn amount_type(mut self, value: TradeQuoteAmountType) -> Self {
        self.amount_type = Some(value);
        self
    }

    pub fn currency(mut self, value: BuyWith) -> Self {
        self.currency = Some(value);
        self
    }

    pub fn slippage_pct(mut self, value: StringEncodedDecimal) -> Self {
        self.slippage_pct = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeQuoteQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`side`](TradeQuoteQueryRequestBuilder::side)
    /// - [`amount`](TradeQuoteQueryRequestBuilder::amount)
    pub fn build(self) -> Result<TradeQuoteQueryRequest, BuildError> {
        Ok(TradeQuoteQueryRequest {
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            amount_type: self.amount_type,
            currency: self.currency,
            slippage_pct: self.slippage_pct,
        })
    }
}
