pub use crate::prelude::*;

/// Broadcast frame containing current holder-balance rows for a subscribed token. It identifies the holder topic, uses event `TOKEN_HOLDER_BALANCES`, and includes the token’s chain and address.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenHolderBalancesEvent {
    /// Token-holder balance update for the token, containing a `holders` array of holder rows. Each row includes the holder wallet, token balance, USD balance, ownership percentage, optional label, and the block number associated with the balance.
    pub data: TokenHolderBalanceUpdate,
    /// Identifies a holder-balance broadcast frame. Always `TOKEN_HOLDER_BALANCES`; use it to dispatch the frame and interpret `data` as a holder-balance update.
    pub event: WsBroadcastTokenHolderBalancesEventEvent,
    /// Identifies the token whose holder balances are reported, including its chain (`chain`) and token contract or mint address (`address`).
    pub meta: TokenTopicMeta,
    /// Origin topic for this holder-balance broadcast, formatted as `token:{chain}:{address}:holders`, where `chain` and `address` identify the token. Frames may also be delivered to the token catch-all topic `token:{chain}:{address}`, so the frame’s topic may differ from that subscription string.
    pub topic: String,
}

impl WsBroadcastTokenHolderBalancesEvent {
    pub fn builder() -> WsBroadcastTokenHolderBalancesEventBuilder {
        <WsBroadcastTokenHolderBalancesEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenHolderBalancesEventBuilder {
    data: Option<TokenHolderBalanceUpdate>,
    event: Option<WsBroadcastTokenHolderBalancesEventEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenHolderBalancesEventBuilder {
    pub fn data(mut self, value: TokenHolderBalanceUpdate) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenHolderBalancesEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTokenHolderBalancesEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTokenHolderBalancesEventBuilder::data)
    /// - [`event`](WsBroadcastTokenHolderBalancesEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenHolderBalancesEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenHolderBalancesEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenHolderBalancesEvent, BuildError> {
        Ok(WsBroadcastTokenHolderBalancesEvent {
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
