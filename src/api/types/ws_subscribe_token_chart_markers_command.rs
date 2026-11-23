pub use crate::prelude::*;

/// Subscribe command for `token:{chain}:{address}:chart_markers`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTokenChartMarkersCommand {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<TokenChartMarkersFilterParams>,
    /// Optional identifier echoed back in the acknowledgement so a client can match it to this command.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Topic matching `token:{chain}:{address}:chart_markers`.
    pub topic: String,
    /// WebSocket command type.
    pub r#type: WsSubscribeTokenChartMarkersCommandType,
}

impl WsSubscribeTokenChartMarkersCommand {
    pub fn builder() -> WsSubscribeTokenChartMarkersCommandBuilder {
        <WsSubscribeTokenChartMarkersCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTokenChartMarkersCommandBuilder {
    params: Option<TokenChartMarkersFilterParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTokenChartMarkersCommandType>,
}

impl WsSubscribeTokenChartMarkersCommandBuilder {
    pub fn params(mut self, value: TokenChartMarkersFilterParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTokenChartMarkersCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTokenChartMarkersCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTokenChartMarkersCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTokenChartMarkersCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTokenChartMarkersCommand, BuildError> {
        Ok(WsSubscribeTokenChartMarkersCommand {
            params: self.params,
            request_id: self.request_id,
            topic: self
                .topic
                .ok_or_else(|| BuildError::missing_field("topic"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
