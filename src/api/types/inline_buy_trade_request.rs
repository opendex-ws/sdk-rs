pub use crate::prelude::*;

/// Inline token-buy request combining buy intent fields with optional complete trade settings. Submitting it initiates a buy using an active execution slot authorized for the authenticated user on the selected chain.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InlineBuyTradeRequest {
    #[serde(flatten)]
    pub buy_intent_fields: BuyIntent,
    /// Settings for this buy. Omit it for `AUTO` gas on both sides, 12% slippage on both sides, no anti-MEV, and no targets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<TradeSettings>,
}

impl InlineBuyTradeRequest {
    pub fn builder() -> InlineBuyTradeRequestBuilder {
        <InlineBuyTradeRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InlineBuyTradeRequestBuilder {
    buy_intent_fields: Option<BuyIntent>,
    settings: Option<TradeSettings>,
}

impl InlineBuyTradeRequestBuilder {
    pub fn buy_intent_fields(mut self, value: BuyIntent) -> Self {
        self.buy_intent_fields = Some(value);
        self
    }

    pub fn settings(mut self, value: TradeSettings) -> Self {
        self.settings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InlineBuyTradeRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_intent_fields`](InlineBuyTradeRequestBuilder::buy_intent_fields)
    pub fn build(self) -> Result<InlineBuyTradeRequest, BuildError> {
        Ok(InlineBuyTradeRequest {
            buy_intent_fields: self
                .buy_intent_fields
                .ok_or_else(|| BuildError::missing_field("buy_intent_fields"))?,
            settings: self.settings,
        })
    }
}
