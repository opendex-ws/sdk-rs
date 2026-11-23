pub use crate::prelude::*;

/// Optional filters and cursor parameters for live bot subscriptions.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotsLivecursorParams {
    /// Return only results on this chain. Omit it for every chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// End of the window. Omit it to start from the newest page.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Maximum items per page. Defaults to 20 and is capped at 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Return only bots following this kind of source. Omit it for every kind.
    #[serde(rename = "sourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<CallerSource>,
    /// Start of the window. Omit it for a live subscription; setting it selects a fixed window and requires `endCursor` too.
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
    /// Return only active or paused bots. Omit it to include both statuses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<BotStatus>,
}

impl BotsLivecursorParams {
    pub fn builder() -> BotsLivecursorParamsBuilder {
        <BotsLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsLivecursorParamsBuilder {
    chain: Option<Chain>,
    end_cursor: Option<String>,
    limit: Option<i64>,
    source_type: Option<CallerSource>,
    start_cursor: Option<String>,
    status: Option<BotStatus>,
}

impl BotsLivecursorParamsBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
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

    pub fn source_type(mut self, value: CallerSource) -> Self {
        self.source_type = Some(value);
        self
    }

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    pub fn status(mut self, value: BotStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsLivecursorParams`].
    pub fn build(self) -> Result<BotsLivecursorParams, BuildError> {
        Ok(BotsLivecursorParams {
            chain: self.chain,
            end_cursor: self.end_cursor,
            limit: self.limit,
            source_type: self.source_type,
            start_cursor: self.start_cursor,
            status: self.status,
        })
    }
}
