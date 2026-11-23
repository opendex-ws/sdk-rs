pub use crate::prelude::*;

/// Query parameters for user_get_pnl
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UserGetPnlQueryRequest {
    pub range: PnlRange,
}

impl UserGetPnlQueryRequest {
    pub fn builder() -> UserGetPnlQueryRequestBuilder {
        <UserGetPnlQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserGetPnlQueryRequestBuilder {
    range: Option<PnlRange>,
}

impl UserGetPnlQueryRequestBuilder {
    pub fn range(mut self, value: PnlRange) -> Self {
        self.range = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserGetPnlQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`range`](UserGetPnlQueryRequestBuilder::range)
    pub fn build(self) -> Result<UserGetPnlQueryRequest, BuildError> {
        Ok(UserGetPnlQueryRequest {
            range: self
                .range
                .ok_or_else(|| BuildError::missing_field("range"))?,
        })
    }
}
