pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WsBroadcastEvent {
    pub data: Value,
    #[serde(default)]
    pub event: String,
    #[serde(rename = "eventType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<WsEventType>,
    #[serde(default)]
    pub topic: String,
}

impl WsBroadcastEvent {
    pub fn builder() -> WsBroadcastEventBuilder {
        <WsBroadcastEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastEventBuilder {
    data: Option<Value>,
    event: Option<String>,
    event_type: Option<WsEventType>,
    topic: Option<String>,
}

impl WsBroadcastEventBuilder {
    pub fn data(mut self, value: Value) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: impl Into<String>) -> Self {
        self.event = Some(value.into());
        self
    }

    pub fn event_type(mut self, value: WsEventType) -> Self {
        self.event_type = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastEventBuilder::data)
    /// - [`event`](WsBroadcastEventBuilder::event)
    /// - [`topic`](WsBroadcastEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastEvent, BuildError> {
        Ok(WsBroadcastEvent {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            event: self
                .event
                .ok_or_else(|| BuildError::missing_field("event"))?,
            event_type: self.event_type,
            topic: self
                .topic
                .ok_or_else(|| BuildError::missing_field("topic"))?,
        })
    }
}
