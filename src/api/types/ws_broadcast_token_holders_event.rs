pub use crate::prelude::*;

/// Live WebSocket broadcast frame for a `TOKEN_HOLDERS` event carrying the current cursor-paginated holder snapshot for the subscribed token topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenHoldersEvent {
    /// Cursor-paginated snapshot of the token’s holders, including holder records, holder counts, and distribution data.
    pub data: TokenHoldersResponse,
    /// Event name for a token-holders broadcast frame. Always `TOKEN_HOLDERS`.
    pub event: WsBroadcastTokenHoldersEventEvent,
    /// Live-window metadata: `windowId` identifies the window, `endCursor` echoes the subscribed end selector independently of snapshot pagination, and `startCursor` appears only for fixed windows.
    pub meta: LivecursorWindowMeta,
    /// Identifies the token whose holder data is being broadcast, in the format `token:{chain}:{address}:holders`, where `chain` is the supported chain name and `address` is the token address.
    pub topic: String,
}

impl WsBroadcastTokenHoldersEvent {
    pub fn builder() -> WsBroadcastTokenHoldersEventBuilder {
        <WsBroadcastTokenHoldersEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenHoldersEventBuilder {
    data: Option<TokenHoldersResponse>,
    event: Option<WsBroadcastTokenHoldersEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenHoldersEventBuilder {
    pub fn data(mut self, value: TokenHoldersResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenHoldersEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTokenHoldersEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTokenHoldersEventBuilder::data)
    /// - [`event`](WsBroadcastTokenHoldersEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenHoldersEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenHoldersEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenHoldersEvent, BuildError> {
        Ok(WsBroadcastTokenHoldersEvent {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            event: self
                .event
                .ok_or_else(|| BuildError::missing_field("event"))?,
            meta: self.meta.ok_or_else(|| BuildError::missing_field("meta"))?,
            topic: self
                .topic
                .ok_or_else(|| BuildError::missing_field("topic"))?,
        })
    }
}
