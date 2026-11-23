pub use crate::prelude::*;

/// WebSocket message carrying `VENUE_FUNDING_STATUS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastVenueFundingStatusEvent {
    pub data: FundingStatus,
    /// Event type. Always `VENUE_FUNDING_STATUS`.
    pub event: WsBroadcastVenueFundingStatusEventEvent,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsBroadcastVenueFundingStatusEvent {
    pub fn builder() -> WsBroadcastVenueFundingStatusEventBuilder {
        <WsBroadcastVenueFundingStatusEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastVenueFundingStatusEventBuilder {
    data: Option<FundingStatus>,
    event: Option<WsBroadcastVenueFundingStatusEventEvent>,
    topic: Option<String>,
}

impl WsBroadcastVenueFundingStatusEventBuilder {
    pub fn data(mut self, value: FundingStatus) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastVenueFundingStatusEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastVenueFundingStatusEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastVenueFundingStatusEventBuilder::data)
    /// - [`event`](WsBroadcastVenueFundingStatusEventBuilder::event)
    /// - [`topic`](WsBroadcastVenueFundingStatusEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastVenueFundingStatusEvent, BuildError> {
        Ok(WsBroadcastVenueFundingStatusEvent {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            event: self
                .event
                .ok_or_else(|| BuildError::missing_field("event"))?,
            topic: self
                .topic
                .ok_or_else(|| BuildError::missing_field("topic"))?,
        })
    }
}
