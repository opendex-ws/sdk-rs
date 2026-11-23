pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsParamsUpdatedControlWindowsValue {
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    pub mode: SubscribedWindowMode,
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<ScannerView>,
    #[serde(rename = "windowId")]
    pub window_id: String,
}

impl WsParamsUpdatedControlWindowsValue {
    pub fn builder() -> WsParamsUpdatedControlWindowsValueBuilder {
        <WsParamsUpdatedControlWindowsValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsParamsUpdatedControlWindowsValueBuilder {
    end_cursor: Option<String>,
    mode: Option<SubscribedWindowMode>,
    start_cursor: Option<String>,
    view: Option<ScannerView>,
    window_id: Option<String>,
}

impl WsParamsUpdatedControlWindowsValueBuilder {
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

    /// Consumes the builder and constructs a [`WsParamsUpdatedControlWindowsValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`mode`](WsParamsUpdatedControlWindowsValueBuilder::mode)
    /// - [`window_id`](WsParamsUpdatedControlWindowsValueBuilder::window_id)
    pub fn build(self) -> Result<WsParamsUpdatedControlWindowsValue, BuildError> {
        Ok(WsParamsUpdatedControlWindowsValue {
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
