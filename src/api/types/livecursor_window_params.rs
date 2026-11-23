pub use crate::prelude::*;

/// Optional cursor boundaries for a subscription window. Leaving `startCursor` unset selects a live window; setting it selects a fixed window and requires `endCursor`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LivecursorWindowParams {
    /// End of the window. Omit it for the topic default. Required when `startCursor` is set.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Start of the window. Omit it for a live subscription; setting it selects a fixed window and requires `endCursor` too.
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
}

impl LivecursorWindowParams {
    pub fn builder() -> LivecursorWindowParamsBuilder {
        <LivecursorWindowParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LivecursorWindowParamsBuilder {
    end_cursor: Option<String>,
    start_cursor: Option<String>,
}

impl LivecursorWindowParamsBuilder {
    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`LivecursorWindowParams`].
    pub fn build(self) -> Result<LivecursorWindowParams, BuildError> {
        Ok(LivecursorWindowParams {
            end_cursor: self.end_cursor,
            start_cursor: self.start_cursor,
        })
    }
}
