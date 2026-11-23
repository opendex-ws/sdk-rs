pub use crate::prelude::*;

/// Authenticated user's live WebSocket frame for the `REFERRAL_CODE` event. It is delivered on the authenticated user's `user:{userId}` topic and contains the user's referral-code payload in `data`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastReferralCodeEvent {
    /// The authenticated user's referral-code payload. `code` is the user's username when available or a generated user code otherwise, and `isUsername` indicates which form is used.
    pub data: ReferralCodeResponse,
    /// Identifies this frame as a referral-code update.
    pub event: WsBroadcastReferralCodeEventEvent,
    /// Live-window metadata: `windowId` identifies the window, `endCursor` echoes the subscribed end selector independently of snapshot pagination, and `startCursor` appears only for fixed windows.
    pub meta: LivecursorWindowMeta,
    /// Identifier for the authenticated user's private broadcast stream, formatted as `user:{userId}`, where `userId` is the user's UUID.
    pub topic: String,
}

impl WsBroadcastReferralCodeEvent {
    pub fn builder() -> WsBroadcastReferralCodeEventBuilder {
        <WsBroadcastReferralCodeEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastReferralCodeEventBuilder {
    data: Option<ReferralCodeResponse>,
    event: Option<WsBroadcastReferralCodeEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastReferralCodeEventBuilder {
    pub fn data(mut self, value: ReferralCodeResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastReferralCodeEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastReferralCodeEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastReferralCodeEventBuilder::data)
    /// - [`event`](WsBroadcastReferralCodeEventBuilder::event)
    /// - [`meta`](WsBroadcastReferralCodeEventBuilder::meta)
    /// - [`topic`](WsBroadcastReferralCodeEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastReferralCodeEvent, BuildError> {
        Ok(WsBroadcastReferralCodeEvent {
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
