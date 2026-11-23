pub use crate::prelude::*;

/// Optional pagination parameters for a bot balance-change WebSocket subscription. Omit both cursors to receive the newest live page, or provide an opaque `endCursor` to continue with older records. `startCursor` may be provided only with `endCursor`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotBalanceChangesLivecursorParams {
    /// End of the window. Omit it to start from the newest page. On its own it does not leave live mode.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Maximum balance changes per page. Defaults to 20 and is capped at 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Start of the window. Omit it for a live subscription; setting it selects a fixed window and requires `endCursor` too.
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
}

impl BotBalanceChangesLivecursorParams {
    pub fn builder() -> BotBalanceChangesLivecursorParamsBuilder {
        <BotBalanceChangesLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotBalanceChangesLivecursorParamsBuilder {
    end_cursor: Option<String>,
    limit: Option<i64>,
    start_cursor: Option<String>,
}

impl BotBalanceChangesLivecursorParamsBuilder {
    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BotBalanceChangesLivecursorParams`].
    pub fn build(self) -> Result<BotBalanceChangesLivecursorParams, BuildError> {
        Ok(BotBalanceChangesLivecursorParams {
            end_cursor: self.end_cursor,
            limit: self.limit,
            start_cursor: self.start_cursor,
        })
    }
}
