pub use crate::prelude::*;

/// Options for loading the initial watchlist page. Use `sources` to select the feed, ranking, source-catalog, and Telegram sections to include. The response is a snapshot; use granular watchlist endpoints to change filters or cursors.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistPageRequest {
    /// Settings for each watchlist-page section. Sections still load when you omit their entry, except `tgChatSenders` and `tgChatTopics`, which need a `chatId`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<WatchlistPageSources>,
}

impl WatchlistPageRequest {
    pub fn builder() -> WatchlistPageRequestBuilder {
        <WatchlistPageRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistPageRequestBuilder {
    sources: Option<WatchlistPageSources>,
}

impl WatchlistPageRequestBuilder {
    pub fn sources(mut self, value: WatchlistPageSources) -> Self {
        self.sources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistPageRequest`].
    pub fn build(self) -> Result<WatchlistPageRequest, BuildError> {
        Ok(WatchlistPageRequest {
            sources: self.sources,
        })
    }
}
