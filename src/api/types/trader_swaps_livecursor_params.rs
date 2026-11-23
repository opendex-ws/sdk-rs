pub use crate::prelude::*;

/// Optional parameters for a trader swaps live subscription. Set `endCursor` to initialize the subscription from a previously returned pagination cursor, or omit it to use the default current window.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TraderSwapsLivecursorParams {
    /// End of the window. Omit it to start from the newest swaps.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
}

impl TraderSwapsLivecursorParams {
    pub fn builder() -> TraderSwapsLivecursorParamsBuilder {
        <TraderSwapsLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderSwapsLivecursorParamsBuilder {
    end_cursor: Option<String>,
}

impl TraderSwapsLivecursorParamsBuilder {
    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TraderSwapsLivecursorParams`].
    pub fn build(self) -> Result<TraderSwapsLivecursorParams, BuildError> {
        Ok(TraderSwapsLivecursorParams {
            end_cursor: self.end_cursor,
        })
    }
}
