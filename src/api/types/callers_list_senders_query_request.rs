pub use crate::prelude::*;

/// Query parameters for callers_list_senders
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CallersListSendersQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl CallersListSendersQueryRequest {
    pub fn builder() -> CallersListSendersQueryRequestBuilder {
        <CallersListSendersQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CallersListSendersQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl CallersListSendersQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CallersListSendersQueryRequest`].
    pub fn build(self) -> Result<CallersListSendersQueryRequest, BuildError> {
        Ok(CallersListSendersQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
