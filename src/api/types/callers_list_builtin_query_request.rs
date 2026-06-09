pub use crate::prelude::*;

/// Query parameters for callers_list_builtin
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CallersListBuiltinQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl CallersListBuiltinQueryRequest {
    pub fn builder() -> CallersListBuiltinQueryRequestBuilder {
        <CallersListBuiltinQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CallersListBuiltinQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl CallersListBuiltinQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CallersListBuiltinQueryRequest`].
    pub fn build(self) -> Result<CallersListBuiltinQueryRequest, BuildError> {
        Ok(CallersListBuiltinQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
