pub use crate::prelude::*;

/// WebSocket broadcast frame containing a complete holder snapshot for a token.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenHolderCountEvent {
    /// Snapshot of the token’s holder counts, holder records, and holder-distribution data at the time of the broadcast.
    pub data: TokenHoldersSnapshot,
    /// Identifies this frame as a token holder-count snapshot.
    pub event: WsBroadcastTokenHolderCountEventEvent,
    /// Identifies the chain and token address for the holder snapshot.
    pub meta: TokenTopicMeta,
    /// Token holders topic used to route this frame, formatted as `token:{chain}:{address}:holders`.
    pub topic: String,
}

impl WsBroadcastTokenHolderCountEvent {
    pub fn builder() -> WsBroadcastTokenHolderCountEventBuilder {
        <WsBroadcastTokenHolderCountEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenHolderCountEventBuilder {
    data: Option<TokenHoldersSnapshot>,
    event: Option<WsBroadcastTokenHolderCountEventEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenHolderCountEventBuilder {
    pub fn data(mut self, value: TokenHoldersSnapshot) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenHolderCountEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTokenHolderCountEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTokenHolderCountEventBuilder::data)
    /// - [`event`](WsBroadcastTokenHolderCountEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenHolderCountEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenHolderCountEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenHolderCountEvent, BuildError> {
        Ok(WsBroadcastTokenHolderCountEvent {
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
