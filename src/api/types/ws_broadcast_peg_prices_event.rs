pub use crate::prelude::*;

/// Live WebSocket frame emitted on the `peg-prices` topic when native-token prices are broadcast.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastPegPricesEvent {
    /// Native-token price data keyed by supported chain symbol: `SOL` and `RH`. See `NativePricesResponse`.
    pub data: NativePricesResponse,
    /// Always `PEG_PRICES`; identifies this frame as a native-token price update on the v2 WebSocket.
    pub event: WsBroadcastPegPricesEventEvent,
    /// WebSocket topic for native-token price updates. Always `peg-prices`; use this literal when subscribing and to identify incoming `PEG_PRICES` broadcast frames, which carry the native-price response payload.
    pub topic: WsBroadcastPegPricesEventTopic,
}

impl WsBroadcastPegPricesEvent {
    pub fn builder() -> WsBroadcastPegPricesEventBuilder {
        <WsBroadcastPegPricesEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastPegPricesEventBuilder {
    data: Option<NativePricesResponse>,
    event: Option<WsBroadcastPegPricesEventEvent>,
    topic: Option<WsBroadcastPegPricesEventTopic>,
}

impl WsBroadcastPegPricesEventBuilder {
    pub fn data(mut self, value: NativePricesResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastPegPricesEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: WsBroadcastPegPricesEventTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastPegPricesEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastPegPricesEventBuilder::data)
    /// - [`event`](WsBroadcastPegPricesEventBuilder::event)
    /// - [`topic`](WsBroadcastPegPricesEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastPegPricesEvent, BuildError> {
        Ok(WsBroadcastPegPricesEvent {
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
