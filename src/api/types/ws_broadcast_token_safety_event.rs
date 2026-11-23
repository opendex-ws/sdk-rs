pub use crate::prelude::*;

/// Full-state WebSocket frame for the `TOKEN_SAFETY` event. Use `topic` and `meta` to associate the token safety snapshot with the subscription window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenSafetyEvent {
    /// Token safety result for the broadcast, including audit and holder information.
    pub data: TokenSafetyResponse,
    /// WebSocket event name for this frame; always `TOKEN_SAFETY`.
    pub event: WsBroadcastTokenSafetyEventEvent,
    /// Live-window metadata: `windowId` identifies the window, `endCursor` echoes the subscribed end selector independently of snapshot pagination, and `startCursor` appears only for fixed windows.
    pub meta: LivecursorWindowMeta,
    /// Subscribed token safety topic in the form `token:{chain}:{address}:{page}`, where `page` is `dev_tokens` or `safety`.
    pub topic: String,
}

impl WsBroadcastTokenSafetyEvent {
    pub fn builder() -> WsBroadcastTokenSafetyEventBuilder {
        <WsBroadcastTokenSafetyEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenSafetyEventBuilder {
    data: Option<TokenSafetyResponse>,
    event: Option<WsBroadcastTokenSafetyEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenSafetyEventBuilder {
    pub fn data(mut self, value: TokenSafetyResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenSafetyEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTokenSafetyEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTokenSafetyEventBuilder::data)
    /// - [`event`](WsBroadcastTokenSafetyEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenSafetyEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenSafetyEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenSafetyEvent, BuildError> {
        Ok(WsBroadcastTokenSafetyEvent {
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
