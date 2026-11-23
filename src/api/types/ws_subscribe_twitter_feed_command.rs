pub use crate::prelude::*;

/// WebSocket command that subscribes the connection to the live Twitter feed on the `twitter:feed` topic. Set `type` to `"subscribe"` and optionally provide `params` to filter the feed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTwitterFeedCommand {
    /// Optional filters for the `twitter:feed` WebSocket subscription. Send a `TwitterFeedFilterParams` object with any of `onlyCa`, `actions` (or `action`), `tags`, `authorHandle`, `authorId`, `minFollowers`, `search`, and `searchMode`. `actions` and `tags` accept arrays or comma-separated strings. `searchMode` accepts `BOTH`, `TOKEN`, or `KEYWORD`, case-insensitively. Supplied criteria use AND semantics, while multiple actions or tags match any listed value. Omit nested fields rather than sending `null`. Filtered acknowledgments and event frames use a normalized topic suffix, such as `twitter:feed?onlyCa=true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<TwitterFeedFilterParams>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. The legacy `request_id` spelling is also accepted; no format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeTwitterFeedCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeTwitterFeedCommandType,
}

impl WsSubscribeTwitterFeedCommand {
    pub fn builder() -> WsSubscribeTwitterFeedCommandBuilder {
        <WsSubscribeTwitterFeedCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTwitterFeedCommandBuilder {
    params: Option<TwitterFeedFilterParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeTwitterFeedCommandTopic>,
    r#type: Option<WsSubscribeTwitterFeedCommandType>,
}

impl WsSubscribeTwitterFeedCommandBuilder {
    pub fn params(mut self, value: TwitterFeedFilterParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeTwitterFeedCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTwitterFeedCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTwitterFeedCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTwitterFeedCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTwitterFeedCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTwitterFeedCommand, BuildError> {
        Ok(WsSubscribeTwitterFeedCommand {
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
