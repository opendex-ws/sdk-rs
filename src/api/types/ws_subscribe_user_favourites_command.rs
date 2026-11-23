pub use crate::prelude::*;

/// Authenticated WebSocket command for subscribing to the `user:favourites` topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeUserFavouritesCommand {
    /// Optional cursor bounds for the authenticated `user:favourites` live subscription. Only `startCursor` and `endCursor` are accepted. Use `endCursor` alone for a live window ending at that cursor, or provide both for a fixed window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<LivecursorWindowParams>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. No format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// The WebSocket topic to subscribe to; must be `user:favourites`.
    pub topic: WsSubscribeUserFavouritesCommandTopic,
    /// Identifies this message as a subscription request.
    pub r#type: WsSubscribeUserFavouritesCommandType,
}

impl WsSubscribeUserFavouritesCommand {
    pub fn builder() -> WsSubscribeUserFavouritesCommandBuilder {
        <WsSubscribeUserFavouritesCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeUserFavouritesCommandBuilder {
    params: Option<LivecursorWindowParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeUserFavouritesCommandTopic>,
    r#type: Option<WsSubscribeUserFavouritesCommandType>,
}

impl WsSubscribeUserFavouritesCommandBuilder {
    pub fn params(mut self, value: LivecursorWindowParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeUserFavouritesCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeUserFavouritesCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeUserFavouritesCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeUserFavouritesCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeUserFavouritesCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeUserFavouritesCommand, BuildError> {
        Ok(WsSubscribeUserFavouritesCommand {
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
