pub use crate::prelude::*;

/// Complete instruction for buying a token, including the purchase amount and unit, when to buy, and optionally the address of the token pair.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BuyIntent {
    #[serde(flatten)]
    pub buy_core_fields: BuyCore,
    /// Pair to trade on. Omit it and the server picks an active pair for the token.
    #[serde(rename = "pairAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pair_address: Option<String>,
}

impl BuyIntent {
    pub fn builder() -> BuyIntentBuilder {
        <BuyIntentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BuyIntentBuilder {
    buy_core_fields: Option<BuyCore>,
    pair_address: Option<String>,
}

impl BuyIntentBuilder {
    pub fn buy_core_fields(mut self, value: BuyCore) -> Self {
        self.buy_core_fields = Some(value);
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BuyIntent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`buy_core_fields`](BuyIntentBuilder::buy_core_fields)
    pub fn build(self) -> Result<BuyIntent, BuildError> {
        Ok(BuyIntent {
            buy_core_fields: self
                .buy_core_fields
                .ok_or_else(|| BuildError::missing_field("buy_core_fields"))?,
            pair_address: self.pair_address,
        })
    }
}
