pub use crate::prelude::*;

/// Query parameters for callers_list_wallets
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CallersListWalletsQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl CallersListWalletsQueryRequest {
    pub fn builder() -> CallersListWalletsQueryRequestBuilder {
        <CallersListWalletsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CallersListWalletsQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl CallersListWalletsQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CallersListWalletsQueryRequest`].
    pub fn build(self) -> Result<CallersListWalletsQueryRequest, BuildError> {
        Ok(CallersListWalletsQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
