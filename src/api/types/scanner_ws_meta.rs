pub use crate::prelude::*;

/// Metadata accompanying a scanner WebSocket snapshot or update, including the cursor for the represented scanner window and, when available, its window identifier and selected scanner view.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerWsMeta {
    /// Cursor for the end of the window this frame covers. Reuse it only with the same topic, view, and filters.
    #[serde(rename = "endCursor")]
    pub end_cursor: String,
    /// Scanner view the window uses. Omitted when the window has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<ScannerWsMetaView>,
    /// Identifier of the subscription window, to tell concurrent subscriptions on one topic apart.
    #[serde(rename = "windowId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

impl ScannerWsMeta {
    pub fn builder() -> ScannerWsMetaBuilder {
        <ScannerWsMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerWsMetaBuilder {
    end_cursor: Option<String>,
    view: Option<ScannerWsMetaView>,
    window_id: Option<String>,
}

impl ScannerWsMetaBuilder {
    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn view(mut self, value: ScannerWsMetaView) -> Self {
        self.view = Some(value);
        self
    }

    pub fn window_id(mut self, value: impl Into<String>) -> Self {
        self.window_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ScannerWsMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`end_cursor`](ScannerWsMetaBuilder::end_cursor)
    pub fn build(self) -> Result<ScannerWsMeta, BuildError> {
        Ok(ScannerWsMeta {
            end_cursor: self
                .end_cursor
                .ok_or_else(|| BuildError::missing_field("end_cursor"))?,
            view: self.view,
            window_id: self.window_id,
        })
    }
}
