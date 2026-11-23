pub use crate::prelude::*;

/// Metadata for a subscribed event window, including its identifier, mode, cursor boundaries, and scanner preset when applicable.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SubscribedWindow {
    /// Opaque cursor identifying the resolved end boundary of the subscribed window. It is omitted or `null` when no end boundary applies; do not confuse it with snapshot pagination cursors.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Whether the subscription covers a fixed cursor range or follows ongoing updates. Fixed windows have explicit start and end cursors; live windows follow updates and may omit a start cursor.
    pub mode: SubscribedWindowMode,
    /// Opaque cursor identifying the start boundary of a fixed subscribed window. It is omitted or `null` when no start boundary applies. When used to request a fixed range, it must be paired with an end cursor and be valid for the selected topic and filters.
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
    /// Scanner preset associated with the window, when applicable: `new`, `trending`, `topVolume`, or `topGainers`. It is omitted or `null` when no scanner preset is associated, including for custom scanner windows and non-scanner windows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<ScannerView>,
    /// Opaque identifier for this subscribed event window. Match it to `meta.windowId` in window-scoped event frames to associate events with the window; do not interpret it as a pagination cursor.
    #[serde(rename = "windowId")]
    pub window_id: String,
}

impl SubscribedWindow {
    pub fn builder() -> SubscribedWindowBuilder {
        <SubscribedWindowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscribedWindowBuilder {
    end_cursor: Option<String>,
    mode: Option<SubscribedWindowMode>,
    start_cursor: Option<String>,
    view: Option<ScannerView>,
    window_id: Option<String>,
}

impl SubscribedWindowBuilder {
    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn mode(mut self, value: SubscribedWindowMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    pub fn view(mut self, value: ScannerView) -> Self {
        self.view = Some(value);
        self
    }

    pub fn window_id(mut self, value: impl Into<String>) -> Self {
        self.window_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubscribedWindow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`mode`](SubscribedWindowBuilder::mode)
    /// - [`window_id`](SubscribedWindowBuilder::window_id)
    pub fn build(self) -> Result<SubscribedWindow, BuildError> {
        Ok(SubscribedWindow {
            end_cursor: self.end_cursor,
            mode: self.mode.ok_or_else(|| BuildError::missing_field("mode"))?,
            start_cursor: self.start_cursor,
            view: self.view,
            window_id: self
                .window_id
                .ok_or_else(|| BuildError::missing_field("window_id"))?,
        })
    }
}
