pub use crate::prelude::*;

/// Query parameters for trader_wallet_funding
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TraderWalletFundingQueryRequest {
    /// Cursor from a previous page. Omit it for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Maximum funding events in the page, from 1 through 100. Defaults to 25; 0 and values above 100 are rejected with 400.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl TraderWalletFundingQueryRequest {
    pub fn builder() -> TraderWalletFundingQueryRequestBuilder {
        <TraderWalletFundingQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderWalletFundingQueryRequestBuilder {
    cursor: Option<String>,
    limit: Option<i64>,
}

impl TraderWalletFundingQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderWalletFundingQueryRequest`].
    pub fn build(self) -> Result<TraderWalletFundingQueryRequest, BuildError> {
        Ok(TraderWalletFundingQueryRequest {
            cursor: self.cursor,
            limit: self.limit,
        })
    }
}

