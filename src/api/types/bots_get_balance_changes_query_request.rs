pub use crate::prelude::*;

/// Query parameters for bots_get_balance_changes
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotsGetBalanceChangesQueryRequest {
    /// Maximum balance changes in the page. Defaults to 20 and is capped at 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Cursor from a previous page. Omit it for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl BotsGetBalanceChangesQueryRequest {
    pub fn builder() -> BotsGetBalanceChangesQueryRequestBuilder {
        <BotsGetBalanceChangesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsGetBalanceChangesQueryRequestBuilder {
    limit: Option<i64>,
    cursor: Option<String>,
}

impl BotsGetBalanceChangesQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BotsGetBalanceChangesQueryRequest`].
    pub fn build(self) -> Result<BotsGetBalanceChangesQueryRequest, BuildError> {
        Ok(BotsGetBalanceChangesQueryRequest {
            limit: self.limit,
            cursor: self.cursor,
        })
    }
}

