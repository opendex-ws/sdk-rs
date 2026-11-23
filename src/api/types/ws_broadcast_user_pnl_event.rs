pub use crate::prelude::*;

/// WebSocket message carrying `USER_PNL` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastUserPnlEvent {
    pub data: UserPnlResponse,
    /// Event type. Always `USER_PNL`.
    pub event: WsBroadcastUserPnlEventEvent,
    pub meta: LivecursorWindowMeta,
    /// Private live user P&L snapshot.
    pub topic: WsBroadcastUserPnlEventTopic,
}

impl WsBroadcastUserPnlEvent {
    pub fn builder() -> WsBroadcastUserPnlEventBuilder {
        <WsBroadcastUserPnlEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastUserPnlEventBuilder {
    data: Option<UserPnlResponse>,
    event: Option<WsBroadcastUserPnlEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<WsBroadcastUserPnlEventTopic>,
}

impl WsBroadcastUserPnlEventBuilder {
    pub fn data(mut self, value: UserPnlResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastUserPnlEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: WsBroadcastUserPnlEventTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastUserPnlEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastUserPnlEventBuilder::data)
    /// - [`event`](WsBroadcastUserPnlEventBuilder::event)
    /// - [`meta`](WsBroadcastUserPnlEventBuilder::meta)
    /// - [`topic`](WsBroadcastUserPnlEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastUserPnlEvent, BuildError> {
        Ok(WsBroadcastUserPnlEvent {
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
