pub use crate::prelude::*;

/// Optional filters for watchlist feeds and live subscriptions. They can restrict chains, current token price and USD market capitalization, the token’s since-call all-time-high multiplier, and wallet swap direction.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WatchlistFiltersCore {
    /// Restricts results to the specified chains. Supported values are `SOL` and `RH`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chains: Option<Vec<Chain>>,
    /// Inclusive upper bound for current market capitalization in USD, encoded as a decimal string. Omitted, `null`, blank, or whitespace-only values leave the bound unset. In HTTP feed search, 0 disables the bound and range values must be non-negative and ordered; in WebSocket live matching, 0 is an active bound and values are compared inclusively without those range checks.
    #[serde(rename = "maxMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_marketcap: Option<String>,
    /// Inclusive upper bound for a token call’s post-call all-time-high market-capitalization multiplier relative to its market capitalization at call time, expressed in x units (`2` means 2×) and supplied as a decimal string. Omission, `null`, or a blank value applies no maximum. HTTP requests reject negative values and a `minMultiplier` greater than this value; HTTP treats `0` as inactive, while live matching treats a supplied `0` as an active inclusive bound.
    #[serde(rename = "maxMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_multiplier: Option<String>,
    /// Inclusive upper bound for the current token price in USD, provided as a decimal string. Omitted, `null`, blank, or whitespace-only values disable this filter. HTTP searches reject negative values and values below `minPrice`; a value of 0 disables the bound. WebSocket matching applies parseable values inclusively, including zero and negative values, and ignores malformed values.
    #[serde(rename = "maxPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_price: Option<String>,
    /// Inclusive lower bound for current market capitalization in USD, supplied as a decimal string. Omission, `null`, or a blank value disables the bound. HTTP requests require a non-negative value no greater than `maxMarketcap` and treat `0` as inactive, while live matching treats `0` as active.
    #[serde(rename = "minMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_marketcap: Option<String>,
    /// Inclusive lower bound for a token call’s since-call all-time-high multiplier, expressed in x units (`2` means 2×) and supplied as a decimal string. Omission, `null`, or a blank value applies no minimum. HTTP requests require a non-negative value no greater than `maxMultiplier` and treat `0` as unset; live matching treats `0` as an inclusive threshold.
    #[serde(rename = "minMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_multiplier: Option<String>,
    /// Inclusive lower bound for the current token price in USD, supplied as a decimal string. Omission, `null`, or a blank value disables the bound. HTTP requests require a non-negative value no greater than `maxPrice` and treat `0` as inactive, while live matching treats `0` as an active inclusive bound.
    #[serde(rename = "minPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_price: Option<String>,
    /// Filters results by swap direction: `BUY` for purchases or `SELL` for sales. Omit it or set it to `null` to include both directions.
    #[serde(rename = "swapType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_type: Option<SwapType>,
}

impl WatchlistFiltersCore {
    pub fn builder() -> WatchlistFiltersCoreBuilder {
        <WatchlistFiltersCoreBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistFiltersCoreBuilder {
    chains: Option<Vec<Chain>>,
    max_marketcap: Option<String>,
    max_multiplier: Option<String>,
    max_price: Option<String>,
    min_marketcap: Option<String>,
    min_multiplier: Option<String>,
    min_price: Option<String>,
    swap_type: Option<SwapType>,
}

impl WatchlistFiltersCoreBuilder {
    pub fn chains(mut self, value: Vec<Chain>) -> Self {
        self.chains = Some(value);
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

    /// Consumes the builder and constructs a [`WatchlistFiltersCore`].
    pub fn build(self) -> Result<WatchlistFiltersCore, BuildError> {
        Ok(WatchlistFiltersCore {
            chains: self.chains,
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
