pub use crate::prelude::*;

/// Live WebSocket broadcast frame for a `TOKEN_DEV_TOKENS` subscription, carrying a developer-token page snapshot for the subscribed token topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenDevTokensEvent {
    /// Current developer-token page for the subscribed token topic, or JSON `null`. When present, includes the developer address, token list, aggregate statistics, and cursor-pagination fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DevTokensResponse>,
    /// Identifies the frame as a developer-token full-state update.
    pub event: WsBroadcastTokenDevTokensEventEvent,
    /// Live subscription-window metadata containing the window identifier and subscribed end cursor, which is serialized as a string. `startCursor` is included only when a start boundary is set; otherwise it is omitted.
    pub meta: LivecursorWindowMeta,
    /// Developer-token subscription topic in the form `token:{chain}:{address}:dev_tokens`; `{chain}` identifies the supported chain and `{address}` identifies the subscribed token or pair address.
    pub topic: String,
}

impl WsBroadcastTokenDevTokensEvent {
    pub fn builder() -> WsBroadcastTokenDevTokensEventBuilder {
        <WsBroadcastTokenDevTokensEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenDevTokensEventBuilder {
    data: Option<DevTokensResponse>,
    event: Option<WsBroadcastTokenDevTokensEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenDevTokensEventBuilder {
    pub fn data(mut self, value: DevTokensResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenDevTokensEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTokenDevTokensEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`event`](WsBroadcastTokenDevTokensEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenDevTokensEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenDevTokensEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenDevTokensEvent, BuildError> {
        Ok(WsBroadcastTokenDevTokensEvent {
            data: self.data,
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
