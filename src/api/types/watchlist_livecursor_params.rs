pub use crate::prelude::*;

/// Parameters for subscribing to a live watchlist feed with optional filters and cursor boundaries.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WatchlistLivecursorParams {
    /// Caller IDs to include. Accepted only on topics that have caller IDs.
    #[serde(rename = "callerIds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_ids: Option<Vec<String>>,
    /// Chains to include. An empty list means all chains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chains: Option<Vec<Chain>>,
    /// End of the window. Omit it for a live window. Required when `startCursor` is set.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Highest token market capitalization in USD to include, as a decimal string.
    #[serde(rename = "maxMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_marketcap: Option<String>,
    /// Highest since-call ATH market-cap multiplier to include, as a decimal string.
    #[serde(rename = "maxMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_multiplier: Option<String>,
    /// Highest token price in USD to include, as a decimal string.
    #[serde(rename = "maxPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_price: Option<String>,
    /// Lowest token market capitalization in USD to include, as a decimal string.
    #[serde(rename = "minMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_marketcap: Option<String>,
    /// Lowest since-call ATH market-cap multiplier to include, as a decimal string.
    #[serde(rename = "minMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_multiplier: Option<String>,
    /// Lowest token price in USD to include, as a decimal string.
    #[serde(rename = "minPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_price: Option<String>,
    /// Start of the window. Omit it for a live subscription; setting it selects a fixed window and requires `endCursor` too.
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
    /// Return only buys or only sells. Rows with no wallet swap direction never match when it is set.
    #[serde(rename = "swapType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_type: Option<SwapType>,
}

impl WatchlistLivecursorParams {
    pub fn builder() -> WatchlistLivecursorParamsBuilder {
        <WatchlistLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistLivecursorParamsBuilder {
    caller_ids: Option<Vec<String>>,
    chains: Option<Vec<Chain>>,
    end_cursor: Option<String>,
    max_marketcap: Option<String>,
    max_multiplier: Option<String>,
    max_price: Option<String>,
    min_marketcap: Option<String>,
    min_multiplier: Option<String>,
    min_price: Option<String>,
    start_cursor: Option<String>,
    swap_type: Option<SwapType>,
}

impl WatchlistLivecursorParamsBuilder {
    pub fn caller_ids(mut self, value: Vec<String>) -> Self {
        self.caller_ids = Some(value);
        self
    }

    pub fn chains(mut self, value: Vec<Chain>) -> Self {
        self.chains = Some(value);
        self
    }

    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn max_marketcap(mut self, value: impl Into<String>) -> Self {
        self.max_marketcap = Some(value.into());
        self
    }

    pub fn max_multiplier(mut self, value: impl Into<String>) -> Self {
        self.max_multiplier = Some(value.into());
        self
    }

    pub fn max_price(mut self, value: impl Into<String>) -> Self {
        self.max_price = Some(value.into());
        self
    }

    pub fn min_marketcap(mut self, value: impl Into<String>) -> Self {
        self.min_marketcap = Some(value.into());
        self
    }

    pub fn min_multiplier(mut self, value: impl Into<String>) -> Self {
        self.min_multiplier = Some(value.into());
        self
    }

    pub fn min_price(mut self, value: impl Into<String>) -> Self {
        self.min_price = Some(value.into());
        self
    }

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    pub fn swap_type(mut self, value: SwapType) -> Self {
        self.swap_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistLivecursorParams`].
    pub fn build(self) -> Result<WatchlistLivecursorParams, BuildError> {
        Ok(WatchlistLivecursorParams {
            caller_ids: self.caller_ids,
            chains: self.chains,
            end_cursor: self.end_cursor,
            max_marketcap: self.max_marketcap,
            max_multiplier: self.max_multiplier,
            max_price: self.max_price,
            min_marketcap: self.min_marketcap,
            min_multiplier: self.min_multiplier,
            min_price: self.min_price,
            start_cursor: self.start_cursor,
            swap_type: self.swap_type,
        })
    }
}
