pub use crate::prelude::*;

/// Resolved descriptor for the replacement page source, including its canonical topic, kind, ownership, and optional subscription-window metadata.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSourceUpdatedControlState {
    /// Identifies whether the source represents an entire topic (`topic`) or a window within a topic (`window`).
    pub kind: PageSourceKind,
    /// Identifies whether the source belongs to the parent subscription (`parent`) or is shared (`shared`).
    pub ownership: PageSourceOwnership,
    /// WebSocket topic associated with this source.
    pub topic: String,
    /// Resolved subscription-window metadata for the source, including its identifier, mode, cursors, and optional scanner view; omitted when no active window is resolved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<SubscribedWindow>,
}

impl WsSourceUpdatedControlState {
    pub fn builder() -> WsSourceUpdatedControlStateBuilder {
        <WsSourceUpdatedControlStateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSourceUpdatedControlStateBuilder {
    kind: Option<PageSourceKind>,
    ownership: Option<PageSourceOwnership>,
    topic: Option<String>,
    window: Option<SubscribedWindow>,
}

impl WsSourceUpdatedControlStateBuilder {
    pub fn kind(mut self, value: PageSourceKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn ownership(mut self, value: PageSourceOwnership) -> Self {
        self.ownership = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn window(mut self, value: SubscribedWindow) -> Self {
        self.window = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSourceUpdatedControlState`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](WsSourceUpdatedControlStateBuilder::kind)
    /// - [`ownership`](WsSourceUpdatedControlStateBuilder::ownership)
    /// - [`topic`](WsSourceUpdatedControlStateBuilder::topic)
    pub fn build(self) -> Result<WsSourceUpdatedControlState, BuildError> {
        Ok(WsSourceUpdatedControlState {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            ownership: self
                .ownership
                .ok_or_else(|| BuildError::missing_field("ownership"))?,
            topic: self
                .topic
                .ok_or_else(|| BuildError::missing_field("topic"))?,
            window: self.window,
        })
    }
}
