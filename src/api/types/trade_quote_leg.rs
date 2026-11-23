pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeQuoteLeg {
    /// Symbol of `inputToken`. Null when the token is not known.
    #[serde(rename = "inputSymbol")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_symbol: Option<String>,
    /// address. Format depends on chain: base58 for Solana, hex 0x-prefixed for EVM chains.
    #[serde(rename = "inputToken")]
    pub input_token: String,
    /// Symbol of `outputToken`. Null when the token is not known.
    #[serde(rename = "outputSymbol")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_symbol: Option<String>,
    /// address. Format depends on chain: base58 for Solana, hex 0x-prefixed for EVM chains.
    #[serde(rename = "outputToken")]
    pub output_token: String,
    /// address. Format depends on chain: base58 for Solana, hex 0x-prefixed for EVM chains.
    pub pool: String,
    /// The venue the leg trades on. Null for a venue this API does not know yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub venue: Option<TradeQuoteLegVenue>,
}

impl TradeQuoteLeg {
    pub fn builder() -> TradeQuoteLegBuilder {
        <TradeQuoteLegBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeQuoteLegBuilder {
    input_symbol: Option<String>,
    input_token: Option<String>,
    output_symbol: Option<String>,
    output_token: Option<String>,
    pool: Option<String>,
    venue: Option<TradeQuoteLegVenue>,
}

impl TradeQuoteLegBuilder {
    pub fn input_symbol(mut self, value: impl Into<String>) -> Self {
        self.input_symbol = Some(value.into());
        self
    }

    pub fn input_token(mut self, value: impl Into<String>) -> Self {
        self.input_token = Some(value.into());
        self
    }

    pub fn output_symbol(mut self, value: impl Into<String>) -> Self {
        self.output_symbol = Some(value.into());
        self
    }

    pub fn output_token(mut self, value: impl Into<String>) -> Self {
        self.output_token = Some(value.into());
        self
    }

    pub fn pool(mut self, value: impl Into<String>) -> Self {
        self.pool = Some(value.into());
        self
    }

    pub fn venue(mut self, value: TradeQuoteLegVenue) -> Self {
        self.venue = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeQuoteLeg`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input_token`](TradeQuoteLegBuilder::input_token)
    /// - [`output_token`](TradeQuoteLegBuilder::output_token)
    /// - [`pool`](TradeQuoteLegBuilder::pool)
    pub fn build(self) -> Result<TradeQuoteLeg, BuildError> {
        Ok(TradeQuoteLeg {
            input_symbol: self.input_symbol,
            input_token: self
                .input_token
                .ok_or_else(|| BuildError::missing_field("input_token"))?,
            output_symbol: self.output_symbol,
            output_token: self
                .output_token
                .ok_or_else(|| BuildError::missing_field("output_token"))?,
            pool: self.pool.ok_or_else(|| BuildError::missing_field("pool"))?,
            venue: self.venue,
        })
    }
}
