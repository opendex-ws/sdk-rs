pub use crate::prelude::*;

/// WebSocket message carrying `VENUE_FUNDING_STATUS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsVenueFundingStatusEventMessage {
    pub data: FundingStatus,
    /// Event type. Always `VENUE_FUNDING_STATUS`.
    pub event: WsVenueFundingStatusEventMessageEvent,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsVenueFundingStatusEventMessage {
    pub fn builder() -> WsVenueFundingStatusEventMessageBuilder {
        <WsVenueFundingStatusEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsVenueFundingStatusEventMessageBuilder {
    data: Option<FundingStatus>,
    event: Option<WsVenueFundingStatusEventMessageEvent>,
    topic: Option<String>,
}

impl WsVenueFundingStatusEventMessageBuilder {
    pub fn data(mut self, value: FundingStatus) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsVenueFundingStatusEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsVenueFundingStatusEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsVenueFundingStatusEventMessageBuilder::data)
    /// - [`event`](WsVenueFundingStatusEventMessageBuilder::event)
    /// - [`topic`](WsVenueFundingStatusEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsVenueFundingStatusEventMessage, BuildError> {
        Ok(WsVenueFundingStatusEventMessage {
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
