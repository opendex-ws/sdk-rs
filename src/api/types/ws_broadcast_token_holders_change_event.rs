pub use crate::prelude::*;

/// WebSocket envelope for live `TOKEN_HOLDERS_CHANGE` updates on a token holders topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenHoldersChangeEvent {
    /// Details the holder-distribution change, including the affected bucket, distribution data, holder information, and the bucket balance as a number and exact decimal string.
    pub data: TokenHolderDistributionUpdate,
    /// Fixed event name `TOKEN_HOLDERS_CHANGE`, used to route the frame as a holder-distribution update.
    pub event: WsBroadcastTokenHoldersChangeEventEvent,
    /// Identifies the token associated with this holders-change event by chain and token address.
    pub meta: TokenTopicMeta,
    /// Token holders topic for the frame, formatted as `token:{chain}:{address}:holders`, where `{chain}` is the chain name and `{address}` is the token address.
    pub topic: String,
}

impl WsBroadcastTokenHoldersChangeEvent {
    pub fn builder() -> WsBroadcastTokenHoldersChangeEventBuilder {
        <WsBroadcastTokenHoldersChangeEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenHoldersChangeEventBuilder {
    data: Option<TokenHolderDistributionUpdate>,
    event: Option<WsBroadcastTokenHoldersChangeEventEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenHoldersChangeEventBuilder {
    pub fn data(mut self, value: TokenHolderDistributionUpdate) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenHoldersChangeEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: TokenTopicMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTokenHoldersChangeEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTokenHoldersChangeEventBuilder::data)
    /// - [`event`](WsBroadcastTokenHoldersChangeEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenHoldersChangeEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenHoldersChangeEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenHoldersChangeEvent, BuildError> {
        Ok(WsBroadcastTokenHoldersChangeEvent {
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
