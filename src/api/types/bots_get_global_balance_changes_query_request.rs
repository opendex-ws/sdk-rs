pub use crate::prelude::*;

/// Query parameters for bots_get_global_balance_changes
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotsGetGlobalBalanceChangesQueryRequest {
    /// Maximum balance changes in the page. Defaults to 20 and is capped at 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Cursor from a previous page. Omit it for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Only return rows from this source family. Omit it to include every family.
    #[serde(rename = "sourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<CallerSource>,
    /// Only return changes on this chain. Omit it to include every chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
}

impl BotsGetGlobalBalanceChangesQueryRequest {
    pub fn builder() -> BotsGetGlobalBalanceChangesQueryRequestBuilder {
        <BotsGetGlobalBalanceChangesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsGetGlobalBalanceChangesQueryRequestBuilder {
    limit: Option<i64>,
    cursor: Option<String>,
    source_type: Option<CallerSource>,
    chain: Option<Chain>,
}

impl BotsGetGlobalBalanceChangesQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn source_type(mut self, value: CallerSource) -> Self {
        self.source_type = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsGetGlobalBalanceChangesQueryRequest`].
    pub fn build(self) -> Result<BotsGetGlobalBalanceChangesQueryRequest, BuildError> {
        Ok(BotsGetGlobalBalanceChangesQueryRequest {
            limit: self.limit,
            cursor: self.cursor,
            source_type: self.source_type,
            chain: self.chain,
        })
    }
}

