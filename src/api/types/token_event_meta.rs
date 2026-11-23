pub use crate::prelude::*;

/// Identifies a WebSocket event category and the associated chain and address.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TokenEventMeta {
    /// Token address associated with the event. Its format depends on `chain`: Solana uses a base58-encoded 32-byte address of up to 44 characters; RH uses a `0x`-prefixed address containing 40 hexadecimal digits.
    pub address: String,
    /// Chain containing the token.
    pub chain: TokenEventMetaChain,
    /// WebSocket event category associated with this metadata. Accepted values are PEG_PRICES, TOKEN_CANDLE, TOKEN_PRICE, TOKEN_STATS, TOKEN_SWAPS, TOKEN_HOLDER_COUNT, TOKEN_HOLDER_BALANCES, TOKEN_HOLDERS_CHANGE, TOKEN_TOP_TRADERS, TOKEN_MIGRATION, SCANNER_TOKENS, and SCANNER_UPDATE.
    #[serde(rename = "eventType")]
    pub event_type: TokenEventMetaEventType,
}

impl TokenEventMeta {
    pub fn builder() -> TokenEventMetaBuilder {
        <TokenEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenEventMetaBuilder {
    address: Option<String>,
    chain: Option<TokenEventMetaChain>,
    event_type: Option<TokenEventMetaEventType>,
}

impl TokenEventMetaBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn chain(mut self, value: TokenEventMetaChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn event_type(mut self, value: TokenEventMetaEventType) -> Self {
        self.event_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](TokenEventMetaBuilder::address)
    /// - [`chain`](TokenEventMetaBuilder::chain)
    /// - [`event_type`](TokenEventMetaBuilder::event_type)
    pub fn build(self) -> Result<TokenEventMeta, BuildError> {
        Ok(TokenEventMeta {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            event_type: self
                .event_type
                .ok_or_else(|| BuildError::missing_field("event_type"))?,
        })
    }
}
