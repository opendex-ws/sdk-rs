pub use crate::prelude::*;

/// Params of a `quote:{chain}:{token}` subscription, and of `update_params`
/// on one: the same inputs as `GET /v2/trade/{chain}/{token}/quote`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeQuoteSubscriptionParams {
    /// BUY: in `amountType` units. SELL: in token units. A number or a decimal string.
    pub amount: String,
    #[serde(rename = "amountType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_type: Option<TradeQuoteAmountType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<BuyWith>,
    /// BUY spends `amount` to get the token. SELL spends `amount` of the token.
    pub side: TradeSide,
    /// Percentage: `1.0` = 1%. Sets `minAmountOut`. A number or a decimal string.
    #[serde(rename = "slippagePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slippage_pct: Option<String>,
}

impl TradeQuoteSubscriptionParams {
    pub fn builder() -> TradeQuoteSubscriptionParamsBuilder {
        <TradeQuoteSubscriptionParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeQuoteSubscriptionParamsBuilder {
    amount: Option<String>,
    amount_type: Option<TradeQuoteAmountType>,
    currency: Option<BuyWith>,
    side: Option<TradeSide>,
    slippage_pct: Option<String>,
}

impl TradeQuoteSubscriptionParamsBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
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

    pub fn side(mut self, value: TradeSide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn slippage_pct(mut self, value: impl Into<String>) -> Self {
        self.slippage_pct = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TradeQuoteSubscriptionParams`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](TradeQuoteSubscriptionParamsBuilder::amount)
    /// - [`side`](TradeQuoteSubscriptionParamsBuilder::side)
    pub fn build(self) -> Result<TradeQuoteSubscriptionParams, BuildError> {
        Ok(TradeQuoteSubscriptionParams {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            amount_type: self.amount_type,
            currency: self.currency,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            slippage_pct: self.slippage_pct,
        })
    }
}
