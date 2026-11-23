pub use crate::prelude::*;

/// Authenticated user WebSocket frame emitted after an affiliate or cashback reward withdrawal succeeds.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastRewardsClaimedConfirmedEvent {
    /// Details confirming a claimed affiliate or cashback reward, including the chain, reward amount, destination address, token, deadline, and signature data. See `RewardsClaimedConfirmed`.
    pub data: RewardsClaimedConfirmed,
    /// Always `REWARDS_CLAIMED_CONFIRMED`, identifying this frame type.
    pub event: WsBroadcastRewardsClaimedConfirmedEventEvent,
    /// Authenticated user topic receiving this frame, formatted as `user:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastRewardsClaimedConfirmedEvent {
    pub fn builder() -> WsBroadcastRewardsClaimedConfirmedEventBuilder {
        <WsBroadcastRewardsClaimedConfirmedEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastRewardsClaimedConfirmedEventBuilder {
    data: Option<RewardsClaimedConfirmed>,
    event: Option<WsBroadcastRewardsClaimedConfirmedEventEvent>,
    topic: Option<String>,
}

impl WsBroadcastRewardsClaimedConfirmedEventBuilder {
    pub fn data(mut self, value: RewardsClaimedConfirmed) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastRewardsClaimedConfirmedEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastRewardsClaimedConfirmedEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastRewardsClaimedConfirmedEventBuilder::data)
    /// - [`event`](WsBroadcastRewardsClaimedConfirmedEventBuilder::event)
    /// - [`topic`](WsBroadcastRewardsClaimedConfirmedEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastRewardsClaimedConfirmedEvent, BuildError> {
        Ok(WsBroadcastRewardsClaimedConfirmedEvent {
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
