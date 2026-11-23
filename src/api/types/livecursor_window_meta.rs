pub use crate::prelude::*;

/// Metadata for a live subscription window, including its opaque identifier and subscribed cursor boundaries.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LivecursorWindowMeta {
    /// End of the window the subscription retains.
    #[serde(rename = "endCursor")]
    pub end_cursor: String,
    /// Start of a fixed window. Omitted for live subscriptions, which have no start.
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
    /// Identifier of the resolved window. It is not the subscription `subId`.
    #[serde(rename = "windowId")]
    pub window_id: String,
}

impl LivecursorWindowMeta {
    pub fn builder() -> LivecursorWindowMetaBuilder {
        <LivecursorWindowMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LivecursorWindowMetaBuilder {
    end_cursor: Option<String>,
    start_cursor: Option<String>,
    window_id: Option<String>,
}

impl LivecursorWindowMetaBuilder {
    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    pub fn window_id(mut self, value: impl Into<String>) -> Self {
        self.window_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`LivecursorWindowMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`end_cursor`](LivecursorWindowMetaBuilder::end_cursor)
    /// - [`window_id`](LivecursorWindowMetaBuilder::window_id)
    pub fn build(self) -> Result<LivecursorWindowMeta, BuildError> {
        Ok(LivecursorWindowMeta {
            end_cursor: self
                .end_cursor
                .ok_or_else(|| BuildError::missing_field("end_cursor"))?,
            start_cursor: self.start_cursor,
            window_id: self
                .window_id
                .ok_or_else(|| BuildError::missing_field("window_id"))?,
        })
    }
}
