pub use crate::prelude::*;

/// Filters used by Custom Signal live subscriptions.
/// Custom Signal calls have no wallet swap side, so this projection does not
/// accept `swapType`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CustomSignalWatchlistFiltersCore {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chains: Option<Vec<Chain>>,
    #[serde(rename = "maxMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_marketcap: Option<String>,
    #[serde(rename = "maxMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_multiplier: Option<String>,
    #[serde(rename = "maxPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_price: Option<String>,
    #[serde(rename = "minMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_marketcap: Option<String>,
    #[serde(rename = "minMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_multiplier: Option<String>,
    #[serde(rename = "minPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_price: Option<String>,
}

impl CustomSignalWatchlistFiltersCore {
    pub fn builder() -> CustomSignalWatchlistFiltersCoreBuilder {
        <CustomSignalWatchlistFiltersCoreBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalWatchlistFiltersCoreBuilder {
    chains: Option<Vec<Chain>>,
    max_marketcap: Option<String>,
    max_multiplier: Option<String>,
    max_price: Option<String>,
    min_marketcap: Option<String>,
    min_multiplier: Option<String>,
    min_price: Option<String>,
}

impl CustomSignalWatchlistFiltersCoreBuilder {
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

    /// Consumes the builder and constructs a [`CustomSignalWatchlistFiltersCore`].
    pub fn build(self) -> Result<CustomSignalWatchlistFiltersCore, BuildError> {
        Ok(CustomSignalWatchlistFiltersCore {
            chains: self.chains,
            max_marketcap: self.max_marketcap,
            max_multiplier: self.max_multiplier,
            max_price: self.max_price,
            min_marketcap: self.min_marketcap,
            min_multiplier: self.min_multiplier,
            min_price: self.min_price,
        })
    }
}
