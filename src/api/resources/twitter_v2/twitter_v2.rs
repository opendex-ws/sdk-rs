use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct TwitterV2Client {
    pub http_client: HttpClient,
}

impl TwitterV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns the directory of tracked X authors, most subscribed first. Use `query` to search by handle or display name.
    ///
    /// # Arguments
    ///
    /// * `query` - Case-insensitive substring of the author's handle or name. Omit it for no filter.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 20 authors.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn twitter_authors(
        &self,
        request: &TwitterAuthorsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TwitterAuthorsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/twitter/authors",
                None,
                QueryBuilder::new()
                    .structured_query("query", request.query.clone())
                    .serialize("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns tracked X events, newest first. Covers posts and profile changes, including handle, display-name, avatar, bio, and banner changes, plus follows and unfollows. Optional filters narrow by author, action, tag, follower count, token contract, or search text.
    ///
    /// ### Live updates
    ///
    /// Subscribe to the public `twitter:feed` topic with the endpoint's filters to receive matching live `TWITTER_EVENT` frames. Action and tag filters accept CSV strings or arrays, are case-insensitive, and use any-match semantics within each list; filter fields are combined. `onlyCa` defaults to `false`, missing follower counts count as 0 for `minFollowers`, and `searchMode` defaults to `BOTH`. `TOKEN` searches token symbols or contract addresses, while `KEYWORD` searches author, event, and referenced-event text or author fields; leading `$` and `@` characters are ignored. Unknown keys, invalid values, and unsupported search modes reject subscription setup. Each frame contains the event in `data`, uses the canonical `twitter:feed` topic with a filter suffix when applicable, and may have `data.id` equal to 0 until persistence assigns a stable ID. No history is replayed. The stream remains active until you unsubscribe or close the connection; use the `subId` from the subscribe acknowledgement to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `twitter_feed` (`twitter:feed`)
    ///
    /// Related messages:
    /// - `TWITTER_EVENT`
    ///
    /// # Arguments
    ///
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 20 events.
    /// * `author_id` - Only return events by this author. Omit it to include every author.
    /// * `author_handle` - Only return events by the author with this handle, matched case-insensitively. Omit it to include every author.
    /// * `actions` - Only return events with these actions, such as `TWEET` or `REPLY`. Omit it to include every action.
    /// * `tags` - Only events whose author carries one of these tags.
    /// * `only_ca` - Whether to return only events that name a token contract address. Defaults to `false`.
    /// * `min_followers` - Inclusive minimum follower count. Unknown counts as zero.
    /// * `search` - Text to search for. A leading `$` or `@` is ignored.
    /// * `search_mode` - Which fields `search` looks at. Defaults to `BOTH`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn twitter_events(
        &self,
        request: &TwitterEventsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TwitterEventsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/twitter/events",
                None,
                QueryBuilder::new()
                    .serialize("cursor", request.cursor.clone())
                    .serialize("authorId", request.author_id.clone())
                    .serialize("authorHandle", request.author_handle.clone())
                    .string_array("actions", request.actions.clone())
                    .string_array("tags", request.tags.clone())
                    .bool("onlyCa", request.only_ca.clone())
                    .serialize("minFollowers", request.min_followers.clone())
                    .serialize("search", request.search.clone())
                    .serialize("searchMode", request.search_mode.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns X events from the authors you subscribe to, newest first. Covers the same post and profile-change events as `/v2/twitter/events`, with the same filters.
    ///
    /// ### Live updates
    ///
    /// Subscribe authentically to `twitter:personal` using the same feed filters as the REST endpoint. Matching events from authors the authenticated user subscribes to arrive as `TWITTER_EVENT` frames with a `TwitterEvent` in `data`; delivery ends when you unsubscribe or close the connection. Filtered frame topics echo a canonical filter suffix, and a live event may have `id` 0 until its persisted event ID is available.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `twitter_personal` (`twitter:personal`)
    ///
    /// Related messages:
    /// - `TWITTER_EVENT`
    ///
    /// # Arguments
    ///
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 20 events.
    /// * `author_id` - Only return events by this author. Omit it to include every author.
    /// * `author_handle` - Only return events by the author with this handle, matched case-insensitively. Omit it to include every author.
    /// * `actions` - Only return events with these actions, such as `TWEET` or `REPLY`. Omit it to include every action.
    /// * `tags` - Only events whose author carries one of these tags.
    /// * `only_ca` - Whether to return only events that name a token contract address. Defaults to `false`.
    /// * `min_followers` - Inclusive minimum follower count. Unknown counts as zero.
    /// * `search` - Text to search for. A leading `$` or `@` is ignored.
    /// * `search_mode` - Which fields `search` looks at. Defaults to `BOTH`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn twitter_feed(
        &self,
        request: &TwitterFeedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TwitterEventsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/twitter/feed",
                None,
                QueryBuilder::new()
                    .serialize("cursor", request.cursor.clone())
                    .serialize("authorId", request.author_id.clone())
                    .serialize("authorHandle", request.author_handle.clone())
                    .string_array("actions", request.actions.clone())
                    .string_array("tags", request.tags.clone())
                    .bool("onlyCa", request.only_ca.clone())
                    .serialize("minFollowers", request.min_followers.clone())
                    .serialize("search", request.search.clone())
                    .serialize("searchMode", request.search_mode.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the X authors you subscribe to, ordered by handle. Use `query` to search by handle or display name.
    ///
    /// # Arguments
    ///
    /// * `query` - Case-insensitive substring of the author's handle or name. Omit it for no filter.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 20 authors.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn twitter_subscriptions(
        &self,
        request: &TwitterSubscriptionsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TwitterAuthorsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/twitter/subscriptions",
                None,
                QueryBuilder::new()
                    .structured_query("query", request.query.clone())
                    .serialize("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Adds an author to your subscriptions. Idempotent. An unknown author returns 404.
    ///
    /// ### Live updates
    ///
    /// This REST operation does not open or return a WebSocket stream. After it succeeds, subscribe an authenticated WebSocket connection to `twitter:personal` to receive `TWITTER_EVENT` frames from the user's subscribed authors. Each frame contains `event: "TWITTER_EVENT"`, the topic name in `topic` (including any canonical filter suffix), and the Twitter event in `data`. Delivery from an author stops when the user unsubscribes or the WebSocket connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `twitter_personal` (`twitter:personal`)
    ///
    /// Related messages:
    /// - `TWITTER_EVENT`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn twitter_subscribe(
        &self,
        request: &TwitterSubscribeRequest,
        options: Option<RequestOptions>,
    ) -> Result<TwitterSubscriptionResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/twitter/subscriptions",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Requires bearer authentication and removes the authenticated user's subscription to the specified Twitter/X author.
    ///
    /// # Arguments
    ///
    /// * `author_id` - Numeric ID of the author to unsubscribe from, as listed by `/v2/twitter/authors`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
    pub async fn twitter_unsubscribe(
        &self,
        author_id: i64,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/twitter/subscriptions/{}", author_id),
                None,
                None,
                options,
            )
            .await
    }
}
