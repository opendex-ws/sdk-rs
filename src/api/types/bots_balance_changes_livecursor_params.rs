pub use crate::prelude::*;

/// Optional parameters for the authenticated global bot balance-change WebSocket feed, including filters, page size, and cursor controls.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotsBalanceChangesLivecursorParams {
    /// Return only balance changes on this chain. Omit it for every chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<BotsBalanceChangesLivecursorParamsChain>,
    /// End of the window. Omit it to start from the newest page. On its own it does not leave live mode.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Maximum balance changes per page. Defaults to 20 and is capped at 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Return only balance changes from bots following this kind of source. Omit it for every kind.
    #[serde(rename = "sourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<BotsBalanceChangesLivecursorParamsSourceType>,
    /// Start of the window. Omit it for a live subscription; setting it selects a fixed window and requires `endCursor` too.
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
}

impl BotsBalanceChangesLivecursorParams {
    pub fn builder() -> BotsBalanceChangesLivecursorParamsBuilder {
        <BotsBalanceChangesLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsBalanceChangesLivecursorParamsBuilder {
    chain: Option<BotsBalanceChangesLivecursorParamsChain>,
    end_cursor: Option<String>,
    limit: Option<i64>,
    source_type: Option<BotsBalanceChangesLivecursorParamsSourceType>,
    start_cursor: Option<String>,
}

impl BotsBalanceChangesLivecursorParamsBuilder {
    pub fn chain(mut self, value: BotsBalanceChangesLivecursorParamsChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn source_type(mut self, value: BotsBalanceChangesLivecursorParamsSourceType) -> Self {
        self.source_type = Some(value);
        self
    }

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BotsBalanceChangesLivecursorParams`].
    pub fn build(self) -> Result<BotsBalanceChangesLivecursorParams, BuildError> {
        Ok(BotsBalanceChangesLivecursorParams {
            chain: self.chain,
            end_cursor: self.end_cursor,
            limit: self.limit,
            source_type: self.source_type,
            start_cursor: self.start_cursor,
        })
    }
}
