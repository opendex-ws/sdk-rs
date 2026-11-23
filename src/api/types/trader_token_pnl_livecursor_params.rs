pub use crate::prelude::*;

/// Parameters for a trader token-PnL livecursor subscription. Select the reporting window and optionally filter positions or choose a result page.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TraderTokenPnlLivecursorParams {
    /// Cursor for the page to fetch. Omit it for the first page, then send `nextCursor` back unchanged.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Return only `ACTIVE` positions, which still hold at least 1% of the tokens bought, or only `PAUSED` ones. Omit it for both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TraderTokenPositionStatus>,
    /// Window the token PnL covers: the current hour, the last 24 hours, or up to 90 days.
    #[serde(rename = "timeRange")]
    pub time_range: TokenTimeRange,
}

impl TraderTokenPnlLivecursorParams {
    pub fn builder() -> TraderTokenPnlLivecursorParamsBuilder {
        <TraderTokenPnlLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderTokenPnlLivecursorParamsBuilder {
    end_cursor: Option<String>,
    status: Option<TraderTokenPositionStatus>,
    time_range: Option<TokenTimeRange>,
}

impl TraderTokenPnlLivecursorParamsBuilder {
    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn status(mut self, value: TraderTokenPositionStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn time_range(mut self, value: TokenTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderTokenPnlLivecursorParams`].
    /// This method will fail if any of the following fields are not set:
    /// - [`time_range`](TraderTokenPnlLivecursorParamsBuilder::time_range)
    pub fn build(self) -> Result<TraderTokenPnlLivecursorParams, BuildError> {
        Ok(TraderTokenPnlLivecursorParams {
            end_cursor: self.end_cursor,
            status: self.status,
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
        })
    }
}
