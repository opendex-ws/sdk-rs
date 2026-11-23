pub use crate::prelude::*;

/// WebSocket message carrying `REFERRAL_COMMISSIONS_SUMMARY` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsReferralCommissionsSummaryEventMessage {
    pub data: CommissionSummaryResponse,
    /// Event type. Always `REFERRAL_COMMISSIONS_SUMMARY`.
    pub event: WsReferralCommissionsSummaryEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsReferralCommissionsSummaryEventMessage {
    pub fn builder() -> WsReferralCommissionsSummaryEventMessageBuilder {
        <WsReferralCommissionsSummaryEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsReferralCommissionsSummaryEventMessageBuilder {
    data: Option<CommissionSummaryResponse>,
    event: Option<WsReferralCommissionsSummaryEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsReferralCommissionsSummaryEventMessageBuilder {
    pub fn data(mut self, value: CommissionSummaryResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsReferralCommissionsSummaryEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsReferralCommissionsSummaryEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsReferralCommissionsSummaryEventMessageBuilder::data)
    /// - [`event`](WsReferralCommissionsSummaryEventMessageBuilder::event)
    /// - [`meta`](WsReferralCommissionsSummaryEventMessageBuilder::meta)
    /// - [`topic`](WsReferralCommissionsSummaryEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsReferralCommissionsSummaryEventMessage, BuildError> {
        Ok(WsReferralCommissionsSummaryEventMessage {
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
