pub use crate::prelude::*;

/// Query parameters for get_callers_feed
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetCallersFeedQueryRequest {
    /// Only return calls from this source. A restriction applies only when exactly one ID is given; several IDs filter nothing.
    #[serde(rename = "callerIds")]
    pub caller_ids: Vec<Option<String>>,
    /// Cursor from a previous page. Omit it for the first page. It is tied to the filters it was issued with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Inclusive minimum current token price in USD. Omit it for no minimum.
    #[serde(rename = "minPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_price: Option<String>,
    /// Inclusive maximum current token price in USD. Omit it for no maximum.
    #[serde(rename = "maxPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_price: Option<String>,
    /// Inclusive minimum multiplier of the token's high since the call. Omit it for no minimum.
    #[serde(rename = "minMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_multiplier: Option<String>,
    /// Inclusive maximum multiplier of the token's high since the call. Omit it for no maximum.
    #[serde(rename = "maxMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_multiplier: Option<String>,
    /// Inclusive minimum current token market cap in USD. Omit it for no minimum.
    #[serde(rename = "minMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_marketcap: Option<String>,
    /// Inclusive maximum current token market cap in USD. Omit it for no maximum.
    #[serde(rename = "maxMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_marketcap: Option<String>,
    /// Only return calls on these chains. Omit it to include every chain.
    pub chains: Vec<Option<GetCallersFeedRequestChainsItem>>,
    /// Accepted and kept in the cursor, but it does not filter caller rows.
    #[serde(rename = "swapType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_type: Option<SwapType>,
}

impl GetCallersFeedQueryRequest {
    pub fn builder() -> GetCallersFeedQueryRequestBuilder {
        <GetCallersFeedQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetCallersFeedQueryRequestBuilder {
    caller_ids: Option<Vec<Option<String>>>,
    cursor: Option<String>,
    min_price: Option<String>,
    max_price: Option<String>,
    min_multiplier: Option<String>,
    max_multiplier: Option<String>,
    min_marketcap: Option<String>,
    max_marketcap: Option<String>,
    chains: Option<Vec<Option<GetCallersFeedRequestChainsItem>>>,
    swap_type: Option<SwapType>,
}

impl GetCallersFeedQueryRequestBuilder {
    pub fn caller_ids(mut self, value: Vec<Option<String>>) -> Self {
        self.caller_ids = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn min_price(mut self, value: impl Into<String>) -> Self {
        self.min_price = Some(value.into());
        self
    }

    pub fn max_price(mut self, value: impl Into<String>) -> Self {
        self.max_price = Some(value.into());
        self
    }

    pub fn min_multiplier(mut self, value: impl Into<String>) -> Self {
        self.min_multiplier = Some(value.into());
        self
    }

    pub fn max_multiplier(mut self, value: impl Into<String>) -> Self {
        self.max_multiplier = Some(value.into());
        self
    }

    pub fn min_marketcap(mut self, value: impl Into<String>) -> Self {
        self.min_marketcap = Some(value.into());
        self
    }

    pub fn max_marketcap(mut self, value: impl Into<String>) -> Self {
        self.max_marketcap = Some(value.into());
        self
    }

    pub fn chains(mut self, value: Vec<Option<GetCallersFeedRequestChainsItem>>) -> Self {
        self.chains = Some(value);
        self
    }

    pub fn swap_type(mut self, value: SwapType) -> Self {
        self.swap_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetCallersFeedQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`caller_ids`](GetCallersFeedQueryRequestBuilder::caller_ids)
    /// - [`chains`](GetCallersFeedQueryRequestBuilder::chains)
    pub fn build(self) -> Result<GetCallersFeedQueryRequest, BuildError> {
        Ok(GetCallersFeedQueryRequest {
            caller_ids: self
                .caller_ids
                .ok_or_else(|| BuildError::missing_field("caller_ids"))?,
            cursor: self.cursor,
            min_price: self.min_price,
            max_price: self.max_price,
            min_multiplier: self.min_multiplier,
            max_multiplier: self.max_multiplier,
            min_marketcap: self.min_marketcap,
            max_marketcap: self.max_marketcap,
            chains: self
                .chains
                .ok_or_else(|| BuildError::missing_field("chains"))?,
            swap_type: self.swap_type,
        })
    }
}
