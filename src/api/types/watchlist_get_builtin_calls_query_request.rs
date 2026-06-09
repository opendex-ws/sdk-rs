pub use crate::prelude::*;

/// Query parameters for watchlist_get_builtin_calls
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WatchlistGetBuiltinCallsQueryRequest {
    #[serde(rename = "callerId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_id: Option<String>,
    #[serde(rename = "minPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_price: Option<StringEncodedDecimal>,
    #[serde(rename = "maxPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_price: Option<StringEncodedDecimal>,
    #[serde(rename = "minMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_multiplier: Option<StringEncodedDecimal>,
    #[serde(rename = "maxMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_multiplier: Option<StringEncodedDecimal>,
    #[serde(rename = "minMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_marketcap: Option<StringEncodedDecimal>,
    #[serde(rename = "maxMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_marketcap: Option<StringEncodedDecimal>,
    #[serde(default)]
    pub chains: Vec<Option<SupportedChainName>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(rename = "cursorTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor_timestamp: Option<i64>,
    #[serde(rename = "swapType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_type: Option<SwapType>,
}

impl WatchlistGetBuiltinCallsQueryRequest {
    pub fn builder() -> WatchlistGetBuiltinCallsQueryRequestBuilder {
        <WatchlistGetBuiltinCallsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistGetBuiltinCallsQueryRequestBuilder {
    caller_id: Option<String>,
    min_price: Option<StringEncodedDecimal>,
    max_price: Option<StringEncodedDecimal>,
    min_multiplier: Option<StringEncodedDecimal>,
    max_multiplier: Option<StringEncodedDecimal>,
    min_marketcap: Option<StringEncodedDecimal>,
    max_marketcap: Option<StringEncodedDecimal>,
    chains: Option<Vec<Option<SupportedChainName>>>,
    limit: Option<i64>,
    cursor_timestamp: Option<i64>,
    swap_type: Option<SwapType>,
}

impl WatchlistGetBuiltinCallsQueryRequestBuilder {
    pub fn caller_id(mut self, value: impl Into<String>) -> Self {
        self.caller_id = Some(value.into());
        self
    }

    pub fn min_price(mut self, value: StringEncodedDecimal) -> Self {
        self.min_price = Some(value);
        self
    }

    pub fn max_price(mut self, value: StringEncodedDecimal) -> Self {
        self.max_price = Some(value);
        self
    }

    pub fn min_multiplier(mut self, value: StringEncodedDecimal) -> Self {
        self.min_multiplier = Some(value);
        self
    }

    pub fn max_multiplier(mut self, value: StringEncodedDecimal) -> Self {
        self.max_multiplier = Some(value);
        self
    }

    pub fn min_marketcap(mut self, value: StringEncodedDecimal) -> Self {
        self.min_marketcap = Some(value);
        self
    }

    pub fn max_marketcap(mut self, value: StringEncodedDecimal) -> Self {
        self.max_marketcap = Some(value);
        self
    }

    pub fn chains(mut self, value: Vec<Option<SupportedChainName>>) -> Self {
        self.chains = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn cursor_timestamp(mut self, value: i64) -> Self {
        self.cursor_timestamp = Some(value);
        self
    }

    pub fn swap_type(mut self, value: SwapType) -> Self {
        self.swap_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistGetBuiltinCallsQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chains`](WatchlistGetBuiltinCallsQueryRequestBuilder::chains)
    pub fn build(self) -> Result<WatchlistGetBuiltinCallsQueryRequest, BuildError> {
        Ok(WatchlistGetBuiltinCallsQueryRequest {
            caller_id: self.caller_id,
            min_price: self.min_price,
            max_price: self.max_price,
            min_multiplier: self.min_multiplier,
            max_multiplier: self.max_multiplier,
            min_marketcap: self.min_marketcap,
            max_marketcap: self.max_marketcap,
            chains: self
                .chains
                .ok_or_else(|| BuildError::missing_field("chains"))?,
            limit: self.limit,
            cursor_timestamp: self.cursor_timestamp,
            swap_type: self.swap_type,
        })
    }
}
