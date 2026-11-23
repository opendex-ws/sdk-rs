pub use crate::prelude::*;

/// Metadata identifying a TOKEN_CANDLE WebSocket series by chain, canonicalized subscription scope, represented pair, timeframe, and value mode.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TokenCandleMeta {
    /// Address the candle series is keyed by, which is the token address for a token subscription and the pair address for a pair-pinned one.
    pub address: String,
    /// Chain containing the subscribed token or pair.
    pub chain: TokenCandleMetaChain,
    /// Measurement represented by each candle: `price` for token price candles or `marketCap` for token market-capitalization candles.
    pub mode: TokenCandleMetaMode,
    /// Address of the pair the candles cover. Differs from `address` on a token-scoped stream or after the pair migrates.
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    /// Candle aggregation interval.
    pub timeframe: TokenCandleMetaTimeframe,
}

impl TokenCandleMeta {
    pub fn builder() -> TokenCandleMetaBuilder {
        <TokenCandleMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenCandleMetaBuilder {
    address: Option<String>,
    chain: Option<TokenCandleMetaChain>,
    mode: Option<TokenCandleMetaMode>,
    pair_address: Option<String>,
    timeframe: Option<TokenCandleMetaTimeframe>,
}

impl TokenCandleMetaBuilder {
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    pub fn chain(mut self, value: TokenCandleMetaChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn mode(mut self, value: TokenCandleMetaMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn timeframe(mut self, value: TokenCandleMetaTimeframe) -> Self {
        self.timeframe = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenCandleMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](TokenCandleMetaBuilder::address)
    /// - [`chain`](TokenCandleMetaBuilder::chain)
    /// - [`mode`](TokenCandleMetaBuilder::mode)
    /// - [`pair_address`](TokenCandleMetaBuilder::pair_address)
    /// - [`timeframe`](TokenCandleMetaBuilder::timeframe)
    pub fn build(self) -> Result<TokenCandleMeta, BuildError> {
        Ok(TokenCandleMeta {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            mode: self.mode.ok_or_else(|| BuildError::missing_field("mode"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            timeframe: self
                .timeframe
                .ok_or_else(|| BuildError::missing_field("timeframe"))?,
        })
    }
}
