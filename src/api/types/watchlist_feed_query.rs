pub use crate::prelude::*;

/// Optional filters and pagination for watchlist feeds. Filter by caller, chain, swap direction, price, market cap, or multiplier. Supported chains are SOL and RH; supported swap directions are BUY and SELL.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WatchlistFeedQuery {
    /// Caller IDs to filter by, repeated or comma-separated. The filter only applies when exactly one distinct ID remains.
    #[serde(rename = "callerIds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_ids: Option<Vec<String>>,
    /// Limits results to the specified chains: `SOL` and `RH`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chains: Option<Vec<Chain>>,
    /// Page to fetch. Omit it for the first page. A cursor only works with the filters it was issued for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Highest current market capitalization in USD to include. Blank or omitted means no upper bound.
    #[serde(rename = "maxMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_marketcap: Option<String>,
    /// Highest peak-since-call multiplier to include, where `2` means 2x. Blank or omitted means no upper bound.
    #[serde(rename = "maxMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_multiplier: Option<String>,
    /// Highest current token price in USD to include. Blank or omitted means no upper bound.
    #[serde(rename = "maxPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_price: Option<String>,
    /// Lowest current market capitalization in USD to include. Blank or omitted means no lower bound.
    #[serde(rename = "minMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_marketcap: Option<String>,
    /// Lowest peak-since-call multiplier to include, where `2` means 2x. Blank or omitted means no lower bound.
    #[serde(rename = "minMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_multiplier: Option<String>,
    /// Lowest current token price in USD to include. Blank or omitted means no lower bound.
    #[serde(rename = "minPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_price: Option<String>,
    /// Only return buys or only sells. It applies to wallet rows only; caller, Telegram, and list rows are never filtered.
    #[serde(rename = "swapType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_type: Option<SwapType>,
}

impl WatchlistFeedQuery {
    pub fn builder() -> WatchlistFeedQueryBuilder {
        <WatchlistFeedQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistFeedQueryBuilder {
    caller_ids: Option<Vec<String>>,
    chains: Option<Vec<Chain>>,
    cursor: Option<String>,
    max_marketcap: Option<String>,
    max_multiplier: Option<String>,
    max_price: Option<String>,
    min_marketcap: Option<String>,
    min_multiplier: Option<String>,
    min_price: Option<String>,
    swap_type: Option<SwapType>,
}

impl WatchlistFeedQueryBuilder {
    pub fn caller_ids(mut self, value: Vec<String>) -> Self {
        self.caller_ids = Some(value);
        self
    }

    pub fn chains(mut self, value: Vec<Chain>) -> Self {
        self.chains = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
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

    pub fn swap_type(mut self, value: SwapType) -> Self {
        self.swap_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistFeedQuery`].
    pub fn build(self) -> Result<WatchlistFeedQuery, BuildError> {
        Ok(WatchlistFeedQuery {
            caller_ids: self.caller_ids,
            chains: self.chains,
            cursor: self.cursor,
            max_marketcap: self.max_marketcap,
            max_multiplier: self.max_multiplier,
            max_price: self.max_price,
            min_marketcap: self.min_marketcap,
            min_multiplier: self.min_multiplier,
            min_price: self.min_price,
            swap_type: self.swap_type,
        })
    }
}
