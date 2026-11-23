pub use crate::prelude::*;

/// Authenticated user's live WebSocket frame for `REFERRAL_COMMISSIONS_SUMMARY`, emitted on the user's `user:{userId}` topic. It contains the complete current referral commission summary in `data` and live subscription-window metadata in `meta`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastReferralCommissionsSummaryEvent {
    /// Complete referral commission summary for the authenticated user, including per-chain USD revenue, total revenue, top referrals, per-chain fee rates, and withdrawable balances. `totalRevenueUsd` is the numeric form.
    pub data: CommissionSummaryResponse,
    /// Identifies this frame as a referral commission summary broadcast.
    pub event: WsBroadcastReferralCommissionsSummaryEventEvent,
    /// Metadata for the live subscription window. `windowId` identifies the window, `endCursor` records its subscribed end selector, and `startCursor` identifies the optional start selector; `startCursor` may be omitted or `null`.
    pub meta: LivecursorWindowMeta,
    /// Authenticated user topic for this broadcast, formatted as `user:{userId}`, where `userId` is the user's UUID.
    pub topic: String,
}

impl WsBroadcastReferralCommissionsSummaryEvent {
    pub fn builder() -> WsBroadcastReferralCommissionsSummaryEventBuilder {
        <WsBroadcastReferralCommissionsSummaryEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastReferralCommissionsSummaryEventBuilder {
    data: Option<CommissionSummaryResponse>,
    event: Option<WsBroadcastReferralCommissionsSummaryEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastReferralCommissionsSummaryEventBuilder {
    pub fn data(mut self, value: CommissionSummaryResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastReferralCommissionsSummaryEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastReferralCommissionsSummaryEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastReferralCommissionsSummaryEventBuilder::data)
    /// - [`event`](WsBroadcastReferralCommissionsSummaryEventBuilder::event)
    /// - [`meta`](WsBroadcastReferralCommissionsSummaryEventBuilder::meta)
    /// - [`topic`](WsBroadcastReferralCommissionsSummaryEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastReferralCommissionsSummaryEvent, BuildError> {
        Ok(WsBroadcastReferralCommissionsSummaryEvent {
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
