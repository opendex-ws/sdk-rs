pub use crate::prelude::*;

/// WebSocket command that subscribes the connection to live updates for the search page. Send `type` as `subscribe` and `topic` as `page:search`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribePageSearchCommand {
    /// Optional search parameters for the `page:search` subscription. Omit it or set it to `null` to use an empty search request; otherwise send a `SearchPageRequest` object with any of `query`, `chain`, `timeFrame`, `cursor`, and `lookup`. Supported chains are `SOL`; supported time frames are `5M`, `1H`, `6H`, and `24H`, with `24H` as the default for queries. Whitespace-only queries are treated as absent. A non-empty `lookup` takes precedence over `query`; entries must use `CHAIN:ADDRESS` format, with at most 50 entries, and lookup metrics always use a fixed `24H` window. The cursor continues the live search window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<SearchPageRequest>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. The legacy `request_id` spelling is also accepted; no format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Topic for subscribing to live search-page updates.
    pub topic: WsSubscribePageSearchCommandTopic,
    /// Command type.
    pub r#type: WsSubscribePageSearchCommandType,
}

impl WsSubscribePageSearchCommand {
    pub fn builder() -> WsSubscribePageSearchCommandBuilder {
        <WsSubscribePageSearchCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribePageSearchCommandBuilder {
    params: Option<SearchPageRequest>,
    request_id: Option<String>,
    topic: Option<WsSubscribePageSearchCommandTopic>,
    r#type: Option<WsSubscribePageSearchCommandType>,
}

impl WsSubscribePageSearchCommandBuilder {
    pub fn params(mut self, value: SearchPageRequest) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribePageSearchCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribePageSearchCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribePageSearchCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribePageSearchCommandBuilder::topic)
    /// - [`r#type`](WsSubscribePageSearchCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribePageSearchCommand, BuildError> {
        Ok(WsSubscribePageSearchCommand {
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
