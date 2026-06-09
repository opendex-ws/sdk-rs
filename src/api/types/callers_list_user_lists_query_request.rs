pub use crate::prelude::*;

/// Query parameters for callers_list_user_lists
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CallersListUserListsQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl CallersListUserListsQueryRequest {
    pub fn builder() -> CallersListUserListsQueryRequestBuilder {
        <CallersListUserListsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CallersListUserListsQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl CallersListUserListsQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CallersListUserListsQueryRequest`].
    pub fn build(self) -> Result<CallersListUserListsQueryRequest, BuildError> {
        Ok(CallersListUserListsQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
