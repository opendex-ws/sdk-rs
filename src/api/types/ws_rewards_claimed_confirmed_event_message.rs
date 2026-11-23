pub use crate::prelude::*;

/// WebSocket message carrying `REWARDS_CLAIMED_CONFIRMED` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsRewardsClaimedConfirmedEventMessage {
    pub data: RewardsClaimedConfirmed,
    /// Event type. Always `REWARDS_CLAIMED_CONFIRMED`.
    pub event: WsRewardsClaimedConfirmedEventMessageEvent,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsRewardsClaimedConfirmedEventMessage {
    pub fn builder() -> WsRewardsClaimedConfirmedEventMessageBuilder {
        <WsRewardsClaimedConfirmedEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsRewardsClaimedConfirmedEventMessageBuilder {
    data: Option<RewardsClaimedConfirmed>,
    event: Option<WsRewardsClaimedConfirmedEventMessageEvent>,
    topic: Option<String>,
}

impl WsRewardsClaimedConfirmedEventMessageBuilder {
    pub fn data(mut self, value: RewardsClaimedConfirmed) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsRewardsClaimedConfirmedEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsRewardsClaimedConfirmedEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsRewardsClaimedConfirmedEventMessageBuilder::data)
    /// - [`event`](WsRewardsClaimedConfirmedEventMessageBuilder::event)
    /// - [`topic`](WsRewardsClaimedConfirmedEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsRewardsClaimedConfirmedEventMessage, BuildError> {
        Ok(WsRewardsClaimedConfirmedEventMessage {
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
