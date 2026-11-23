use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct WatchlistV2Client {
    pub http_client: HttpClient,
}

impl WatchlistV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns up to 20 visible token-call items in newest-first order. Unauthenticated requests include public caller calls; authenticated requests also include the user's Telegram, saved-list, and tracked-wallet sources. Saved-list rows triggered by Telegram are included when their complete trigger context is available; only legacy incomplete rows are omitted.
    ///
    /// ### Live updates
    ///
    /// Follow this feed with `WATCHLIST_CALL` WebSocket events. Subscribe to `watchlist:callers` without authentication; authenticated clients may also subscribe to `watchlist:lists`, `watchlist:wallets`, and `watchlist:tg`. Each event contains `topic`, `event`, `meta`, and the watchlist call item in `data`, and continues until unsubscribed or the socket closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_callers` (`watchlist:callers`)
    /// - `watchlist_integrations` (`watchlist:integrations`)
    /// - `watchlist_lists` (`watchlist:lists`)
    /// - `watchlist_wallets` (`watchlist:wallets`)
    /// - `watchlist_tg` (`watchlist:tg`)
    ///
    /// Related messages:
    /// - `WATCHLIST_CALL`
    /// - `WATCHLIST_FEED`
    ///
    /// # Arguments
    ///
    /// * `caller_ids` - Only return calls from this source. A restriction applies only when exactly one ID is given; several IDs filter nothing.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. It is tied to the filters it was issued with.
    /// * `min_price` - Inclusive minimum current token price in USD. Omit it for no minimum.
    /// * `max_price` - Inclusive maximum current token price in USD. Omit it for no maximum.
    /// * `min_multiplier` - Inclusive minimum multiplier of the token's high since the call. Omit it for no minimum.
    /// * `max_multiplier` - Inclusive maximum multiplier of the token's high since the call. Omit it for no maximum.
    /// * `min_marketcap` - Inclusive minimum current token market cap in USD. Omit it for no minimum.
    /// * `max_marketcap` - Inclusive maximum current token market cap in USD. Omit it for no maximum.
    /// * `chains` - Only return calls on these chains. Omit it to include every chain.
    /// * `swap_type` - Only filters tracked-wallet rows. Caller, Telegram, and saved-list rows are returned whatever the value.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_all_feed(
        &self,
        request: &GetAllFeedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistFeedResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/feed/all",
                None,
                QueryBuilder::new()
                    .string_array("callerIds", request.caller_ids.clone())
                    .string("cursor", request.cursor.clone())
                    .string("minPrice", request.min_price.clone())
                    .string("maxPrice", request.max_price.clone())
                    .string("minMultiplier", request.min_multiplier.clone())
                    .string("maxMultiplier", request.max_multiplier.clone())
                    .string("minMarketcap", request.min_marketcap.clone())
                    .string("maxMarketcap", request.max_marketcap.clone())
                    .serialize_array("chains", request.chains.clone())
                    .serialize("swapType", request.swap_type.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns a public, cursor-paginated feed of recent token calls from builtin callers. Filter results by caller IDs, chains, swap direction, current price, post-call all-time-high multiplier, or current market capitalization. Use the returned cursor fields to navigate between pages.
    ///
    /// ### Live updates
    ///
    /// Without authentication, subscribe to `watchlist:callers` for all public callers or `watchlist:callers:{id}` for one caller. Each matching `WATCHLIST_CALL` frame contains the complete call item in `data`; updates continue until you unsubscribe or close the WebSocket connection.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_callers` (`watchlist:callers`)
    /// - `watchlist_callers_id` (`watchlist:callers:{id}`)
    ///
    /// Related messages:
    /// - `WATCHLIST_CALL`
    ///
    /// # Arguments
    ///
    /// * `caller_ids` - Only return calls from this source. A restriction applies only when exactly one ID is given; several IDs filter nothing.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. It is tied to the filters it was issued with.
    /// * `min_price` - Inclusive minimum current token price in USD. Omit it for no minimum.
    /// * `max_price` - Inclusive maximum current token price in USD. Omit it for no maximum.
    /// * `min_multiplier` - Inclusive minimum multiplier of the token's high since the call. Omit it for no minimum.
    /// * `max_multiplier` - Inclusive maximum multiplier of the token's high since the call. Omit it for no maximum.
    /// * `min_marketcap` - Inclusive minimum current token market cap in USD. Omit it for no minimum.
    /// * `max_marketcap` - Inclusive maximum current token market cap in USD. Omit it for no maximum.
    /// * `chains` - Only return calls on these chains. Omit it to include every chain.
    /// * `swap_type` - Accepted and kept in the cursor, but it does not filter caller rows.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_callers_feed(
        &self,
        request: &GetCallersFeedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistFeedResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/feed/callers",
                None,
                QueryBuilder::new()
                    .string_array("callerIds", request.caller_ids.clone())
                    .string("cursor", request.cursor.clone())
                    .string("minPrice", request.min_price.clone())
                    .string("maxPrice", request.max_price.clone())
                    .string("minMultiplier", request.min_multiplier.clone())
                    .string("maxMultiplier", request.max_multiplier.clone())
                    .string("minMarketcap", request.min_marketcap.clone())
                    .string("maxMarketcap", request.max_marketcap.clone())
                    .serialize_array("chains", request.chains.clone())
                    .serialize("swapType", request.swap_type.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Read custom-signal calls for the organization selected by the request host. No user session is required. Supply call filters as separate query parameters, such as `minPrice` and chains. This feed does not support `metaFilter`; any supplied value returns 400. Each caller identifies its integration. `callerMeta` contains `integrationId` and the custom values stored with the call. Pages contain at most 20 calls, newest acceptance time first, then descending call UUID. Omit cursor or send an empty cursor for the first page. Reuse cursors only with the same organization, feed, and filters. Cursor snapshots expire 120 seconds after creation; after an expiry error (400), restart without a cursor.
    ///
    /// ### Live updates
    ///
    /// The complete organization integration feed is emitted as a WATCHLIST_FEED replacement-state window.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_integrations` (`watchlist:integrations`)
    ///
    /// Related messages:
    /// - `WATCHLIST_FEED`
    ///
    /// # Arguments
    ///
    /// * `min_price` - Minimum current token price in USD, as a decimal query string.
    /// * `max_price` - Maximum current token price in USD, as a decimal query string.
    /// * `min_multiplier` - Minimum since-call all-time-high market-cap multiplier, as a decimal query string.
    /// * `max_multiplier` - Maximum since-call all-time-high market-cap multiplier, as a decimal query string.
    /// * `min_marketcap` - Minimum current token market capitalization in USD, as a decimal query string.
    /// * `max_marketcap` - Maximum current token market capitalization in USD, as a decimal query string.
    /// * `chains` - Chains to include. Accepts bracketed, repeated, and CSV `chains` values.
    /// * `cursor` - Opaque cursor from this feed with the same filters. Omit for the first page.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_all_integrations_feed(
        &self,
        request: &GetAllIntegrationsFeedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CustomSignalWatchlistFeedResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/feed/integrations",
                None,
                QueryBuilder::new()
                    .string("minPrice", request.min_price.clone())
                    .string("maxPrice", request.max_price.clone())
                    .string("minMultiplier", request.min_multiplier.clone())
                    .string("maxMultiplier", request.max_multiplier.clone())
                    .string("minMarketcap", request.min_marketcap.clone())
                    .string("maxMarketcap", request.max_marketcap.clone())
                    .serialize_array("chains", request.chains.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Read custom-signal calls from one integration on the organization host. No user session is required. Supply call filters as separate query parameters. `metaFilter` is a URL-encoded JSON array of predicates on historical filterable metadata fields. All predicates must match. Use the active schema to build new filters and filter-fields to resolve saved field keys. `callerMeta` contains `integrationId` and the values stored when each call was accepted. Pages contain at most 20 calls, newest acceptance time first, then descending call UUID. Omit cursor or send an empty cursor for the first page. Reuse cursors only with the same organization, feed, and filters. Cursor snapshots expire 120 seconds after creation; after an expiry error (400), restart without a cursor.
    ///
    /// ### Live updates
    ///
    /// The complete integration feed is emitted as a WATCHLIST_FEED replacement-state window.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_integrations_id` (`watchlist:integrations:{integrationId}`)
    ///
    /// Related messages:
    /// - `WATCHLIST_FEED`
    ///
    /// # Arguments
    ///
    /// * `integration_id` - Custom integration ID
    /// * `min_price` - Minimum current token price in USD, as a decimal query string.
    /// * `max_price` - Maximum current token price in USD, as a decimal query string.
    /// * `min_multiplier` - Minimum since-call all-time-high market-cap multiplier, as a decimal query string.
    /// * `max_multiplier` - Maximum since-call all-time-high market-cap multiplier, as a decimal query string.
    /// * `min_marketcap` - Minimum current token market capitalization in USD, as a decimal query string.
    /// * `max_marketcap` - Maximum current token market capitalization in USD, as a decimal query string.
    /// * `chains` - Chains to include. Accepts bracketed, repeated, and CSV `chains` values.
    /// * `cursor` - Opaque cursor from this feed with the same filters. Omit for the first page.
    /// * `meta_filter` - JSON-text predicate array for this integration's historical filterable fields. All predicates must match. URL-encode once; numbers and booleans remain JSON values. Example: [{"field":"followers","op":"gte","value":1500},{"field":"tags","op":"containsAll","value":["research","momentum"]}]. Omit or use [] for no metadata filter. At most 32 predicates and 8192 bytes.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_integration_feed(
        &self,
        integration_id: &str,
        request: &GetIntegrationFeedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CustomSignalWatchlistFeedResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/watchlist/feed/integrations/{}", integration_id),
                None,
                QueryBuilder::new()
                    .string("minPrice", request.min_price.clone())
                    .string("maxPrice", request.max_price.clone())
                    .string("minMultiplier", request.min_multiplier.clone())
                    .string("maxMultiplier", request.max_multiplier.clone())
                    .string("minMarketcap", request.min_marketcap.clone())
                    .string("maxMarketcap", request.max_marketcap.clone())
                    .serialize_array("chains", request.chains.clone())
                    .string("cursor", request.cursor.clone())
                    .string("metaFilter", request.meta_filter.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Requires bearer authentication and returns a cursor-paginated feed of recent token calls from the signed-in user's saved lists. Optional filters include list ID, price, post-call all-time-high multiplier, market capitalization, chain, and swap direction.
    ///
    /// ### Live updates
    ///
    /// Requires authentication. Subscribe to `watchlist:lists` for updates from all saved lists or `watchlist:lists:{id}` for one list. Each update is a `WATCHLIST_CALL` frame whose `data` is a watchlist call item; retain the subscription acknowledgement's `subId` for unsubscribing. Subscriptions remain active until unsubscribed or the WebSocket closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_lists` (`watchlist:lists`)
    /// - `watchlist_lists_id` (`watchlist:lists:{id}`)
    ///
    /// Related messages:
    /// - `WATCHLIST_CALL`
    ///
    /// # Arguments
    ///
    /// * `caller_ids` - Only return calls from this source. A restriction applies only when exactly one ID is given; several IDs filter nothing.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. It is tied to the filters it was issued with.
    /// * `min_price` - Inclusive minimum current token price in USD. Omit it for no minimum.
    /// * `max_price` - Inclusive maximum current token price in USD. Omit it for no maximum.
    /// * `min_multiplier` - Inclusive minimum multiplier of the token's high since the call. Omit it for no minimum.
    /// * `max_multiplier` - Inclusive maximum multiplier of the token's high since the call. Omit it for no maximum.
    /// * `min_marketcap` - Inclusive minimum current token market cap in USD. Omit it for no minimum.
    /// * `max_marketcap` - Inclusive maximum current token market cap in USD. Omit it for no maximum.
    /// * `chains` - Only return calls on these chains. Omit it to include every chain.
    /// * `swap_type` - Accepted and kept in the cursor, but it does not filter saved-list rows.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_lists_feed(
        &self,
        request: &GetListsFeedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistFeedResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/feed/lists",
                None,
                QueryBuilder::new()
                    .string_array("callerIds", request.caller_ids.clone())
                    .string("cursor", request.cursor.clone())
                    .string("minPrice", request.min_price.clone())
                    .string("maxPrice", request.max_price.clone())
                    .string("minMultiplier", request.min_multiplier.clone())
                    .string("maxMultiplier", request.max_multiplier.clone())
                    .string("minMarketcap", request.min_marketcap.clone())
                    .string("maxMarketcap", request.max_marketcap.clone())
                    .serialize_array("chains", request.chains.clone())
                    .serialize("swapType", request.swap_type.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns recent token calls from the authenticated user's connected Telegram sources, optionally filtered by caller ID, chain, USD price, ATH multiplier, USD market cap, or swap direction. Results are cursor-paginated.
    ///
    /// ### Live updates
    ///
    /// For live Telegram-source calls, authenticate to the v2 WebSocket and subscribe to `watchlist:tg` for all calls or `watchlist:tg:{filterId}` for one Telegram filter. The server emits `WATCHLIST_CALL` frames with the call item in `data` until you unsubscribe or close the connection; use the `subId` from the `subscribed` acknowledgement in the `unsubscribe` command.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_tg` (`watchlist:tg`)
    /// - `watchlist_tg_filter` (`watchlist:tg:{filterId}`)
    ///
    /// Related messages:
    /// - `WATCHLIST_CALL`
    ///
    /// # Arguments
    ///
    /// * `caller_ids` - Only return calls from this source. A restriction applies only when exactly one ID is given; several IDs filter nothing.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. It is tied to the filters it was issued with.
    /// * `min_price` - Inclusive minimum current token price in USD. Omit it for no minimum.
    /// * `max_price` - Inclusive maximum current token price in USD. Omit it for no maximum.
    /// * `min_multiplier` - Inclusive minimum multiplier of the token's high since the call. Omit it for no minimum.
    /// * `max_multiplier` - Inclusive maximum multiplier of the token's high since the call. Omit it for no maximum.
    /// * `min_marketcap` - Inclusive minimum current token market cap in USD. Omit it for no minimum.
    /// * `max_marketcap` - Inclusive maximum current token market cap in USD. Omit it for no maximum.
    /// * `chains` - Only return calls on these chains. Omit it to include every chain.
    /// * `swap_type` - Accepted and kept in the cursor, but it does not filter Telegram rows.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_tg_feed(
        &self,
        request: &GetTgFeedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistFeedResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/feed/tg",
                None,
                QueryBuilder::new()
                    .string_array("callerIds", request.caller_ids.clone())
                    .string("cursor", request.cursor.clone())
                    .string("minPrice", request.min_price.clone())
                    .string("maxPrice", request.max_price.clone())
                    .string("minMultiplier", request.min_multiplier.clone())
                    .string("maxMultiplier", request.max_multiplier.clone())
                    .string("minMarketcap", request.min_marketcap.clone())
                    .string("maxMarketcap", request.max_marketcap.clone())
                    .serialize_array("chains", request.chains.clone())
                    .serialize("swapType", request.swap_type.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Requires a bearer token. Returns up to 20 newest-first token-call rows from wallets tracked by the authenticated user. Optional query parameters filter by caller or source ID, chain, swap direction, current USD price, post-call ATH multiplier, or current USD market capitalization.
    ///
    /// ### Live updates
    ///
    /// Authenticated WebSocket subscriptions for this feed emit `WATCHLIST_CALL` messages on `watchlist:wallets` or `watchlist:wallets:{id}`; the wallet ID is a UUID. The call item is in `data`, and subscriptions accept the feed's filters and livecursor parameters. Events continue until the client unsubscribes with the acknowledgement `subId` or closes the connection.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_wallets` (`watchlist:wallets`)
    /// - `watchlist_wallets_id` (`watchlist:wallets:{id}`)
    ///
    /// Related messages:
    /// - `WATCHLIST_CALL`
    ///
    /// # Arguments
    ///
    /// * `caller_ids` - Only return calls from this source. A restriction applies only when exactly one ID is given; several IDs filter nothing.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. It is tied to the filters it was issued with.
    /// * `min_price` - Inclusive minimum current token price in USD. Omit it for no minimum.
    /// * `max_price` - Inclusive maximum current token price in USD. Omit it for no maximum.
    /// * `min_multiplier` - Inclusive minimum multiplier of the token's high since the call. Omit it for no minimum.
    /// * `max_multiplier` - Inclusive maximum multiplier of the token's high since the call. Omit it for no maximum.
    /// * `min_marketcap` - Inclusive minimum current token market cap in USD. Omit it for no minimum.
    /// * `max_marketcap` - Inclusive maximum current token market cap in USD. Omit it for no maximum.
    /// * `chains` - Only return calls on these chains. Omit it to include every chain.
    /// * `swap_type` - Only return calls in this direction. Omit it to include both.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_wallets_feed(
        &self,
        request: &GetWalletsFeedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistFeedResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/feed/wallets",
                None,
                QueryBuilder::new()
                    .string_array("callerIds", request.caller_ids.clone())
                    .string("cursor", request.cursor.clone())
                    .string("minPrice", request.min_price.clone())
                    .string("maxPrice", request.max_price.clone())
                    .string("minMultiplier", request.min_multiplier.clone())
                    .string("maxMultiplier", request.max_multiplier.clone())
                    .string("minMarketcap", request.min_marketcap.clone())
                    .string("maxMarketcap", request.max_marketcap.clone())
                    .serialize_array("chains", request.chains.clone())
                    .serialize("swapType", request.swap_type.clone())
                    .build(),
                options,
            )
            .await
    }

    /// List integrations for the organization selected by the request host. No user session is required. The top-level enabled flag reports the organization feature setting. Each descriptor contains id, name, `photoId`, and enabled. `photoId` is `null` when no avatar is set. Disabled descriptors remain present, and disabled integrations remain readable through the caller and ranking routes.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_integrations(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<CustomSignalIntegrationsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/integrations",
                None,
                None,
                options,
            )
            .await
    }

    /// Resolve saved metadata filter keys for one integration on the organization host. No user session is required. The response contains permanent field types for fields that were filterable in any published revision, including removed fields. `everOptional` is `true` if a field was optional in a published revision or was later removed; only those fields support exists. Absence before a field was first added does not set this flag. `knownEnumOptions` is the union of enum options across published revisions and can include options no longer active. It does not show which values occurred in calls. Unknown or never-filterable keys return 400.
    ///
    /// # Arguments
    ///
    /// * `integration_id` - Custom integration ID
    /// * `field_keys` - URL-encoded JSON-text array of at most 32 metadata field keys, with at most 8192 bytes after URL decoding. An empty array returns an empty fields array. Keys must be distinct without regard to ASCII case and must match the published key spelling. Each key must have been filterable in a published schema. Results include removed fields and are ordered by field key.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_filter_fields(
        &self,
        integration_id: &str,
        request: &GetFilterFieldsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CustomSignalFilterFieldsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/watchlist/integrations/{}/filter-fields", integration_id),
                None,
                QueryBuilder::new()
                    .string("fieldKeys", request.field_keys.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Read the published schema for an integration on the organization host. No user session is required. revision identifies the active version; fields defines custom metadata at the webhook request root, and `jsonSchema` is the complete generated JSON Schema for that request. required controls whether a field must be present, and filterable controls whether new filters can use it. Number min and max are canonical decimal strings in field configuration; webhook values, `callerMeta` values, filter operands, and JSON Schema minimum and maximum are numeric values. Use filter-fields to recover definitions for saved filters from older revisions.
    ///
    /// # Arguments
    ///
    /// * `integration_id` - Custom integration ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_active_schema(
        &self,
        integration_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<CustomSignalSchemaResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/watchlist/integrations/{}/schema", integration_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Creates a saved token watchlist list owned by the authenticated user. Send `name` and `tokenFilter` in JSON; `imageData` is optional Base64-encoded JPEG, PNG, WebP, or GIF data, limited to 5 MB decoded and 256×256 pixels. Returns the created `LIST` source item and requires a bearer token.
    ///
    /// ### Live updates
    ///
    /// After a successful create, authenticated subscriptions to `watchlist:sources:lists` and/or `watchlist:ranking:lists` may receive full-state `WATCHLIST_SOURCES` and `WATCHLIST_RANKING` frames. Optional subscription parameters can select cursors and filters. Each frame includes `topic`, `event`, `data`, and `meta`. Use the subscription acknowledgement's `subId` to unsubscribe; subscriptions also end when the WebSocket closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_lists` (`watchlist:sources:lists`)
    /// - `watchlist_ranking_lists` (`watchlist:ranking:lists`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    /// - `WATCHLIST_RANKING`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create_list(
        &self,
        request: &CreateListSourceRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistSourceItem, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/watchlist/manage/lists/create",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn get_list(
        &self,
        list_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistSourceItem, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/watchlist/manage/lists/{}", list_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Requires bearer authentication. Soft-deletes an active saved watchlist owned by the authenticated user and returns its deleted ID as a string. Returns 404 if the list or its associated filter is missing or inactive, if the list was already deleted, or if it is not owned by the user.
    ///
    /// ### Live updates
    ///
    /// After a successful deletion, authenticated subscriptions to `watchlist:sources:lists` or `watchlist:ranking:lists` receive related full-state updates as `WATCHLIST_SOURCES` or `WATCHLIST_RANKING` events. Each event includes `topic`, `event`, `data`, and `meta`; subscriptions remain active until unsubscribed or the connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_lists` (`watchlist:sources:lists`)
    /// - `watchlist_ranking_lists` (`watchlist:ranking:lists`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    /// - `WATCHLIST_RANKING`
    ///
    /// # Arguments
    ///
    /// * `list_id` - Identifier of the saved list to delete. It must be active and owned by you.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn delete_list(
        &self,
        list_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeleteListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/watchlist/manage/lists/{}/delete", list_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Requires bearer authentication. Replaces the saved list identified by `listId`, including its name, token filter, and image, for the authenticated user. Returns the resulting `WatchlistSourceItem`. Omit `imageData` or send `null` to clear the image.
    ///
    /// ### Live updates
    ///
    /// After a successful update, authenticated subscriptions to `watchlist:sources:lists` or `watchlist:ranking:lists` can receive `WATCHLIST_SOURCES` or `WATCHLIST_RANKING` full-state broadcast frames. Each frame places the corresponding response in `data`; streaming continues until unsubscribed or the WebSocket closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_lists` (`watchlist:sources:lists`)
    /// - `watchlist_ranking_lists` (`watchlist:ranking:lists`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    /// - `WATCHLIST_RANKING`
    ///
    /// # Arguments
    ///
    /// * `list_id` - Identifier of the saved list to update. It must be active and owned by you.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn update_list(
        &self,
        list_id: &str,
        request: &CreateListSourceRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistSourceItem, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("v2/watchlist/manage/lists/{}/update", list_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Lists the authenticated user's full synced Telegram chat inventory. Each chat includes its identity, type, photo and state fields, and optional filter details; enabled chats include filter details when available.
    ///
    /// ### Live updates
    ///
    /// Authenticated live updates for the user's managed Telegram chats are published on `watchlist:tg_chats` to the user's `user:{userId}` topic. Subscribe with authentication to receive `WATCHLIST_TG_CHATS` broadcast frames; the full updated chat array is in `data`. Delivery continues until unsubscribe or connection close; use the subscription acknowledgement's `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_tg_chats` (`watchlist:tg_chats`)
    ///
    /// Related messages:
    /// - `WATCHLIST_TG_CHATS`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_chats(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<Vec<TgManagedChat>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/manage/tg/chats",
                None,
                None,
                options,
            )
            .await
    }

    /// Enables call collection for 1-50 of the caller's Telegram chats at once. Every ID is checked first, so one invalid or foreign ID rejects the whole batch with 400 and enables nothing. Duplicates are applied once.
    ///
    /// ### Live updates
    ///
    /// Authenticated subscriptions related to this operation may receive `WATCHLIST_SOURCES`, `WATCHLIST_RANKING`, `USER_TG_STATUS`, and `WATCHLIST_TG_CHATS` events on `watchlist:sources:tg`, `watchlist:ranking:tg`, `watchlist:tg_login_status`, and `watchlist:tg_chats`, respectively. Delivery is independent of the HTTP response and ends when the subscription is unsubscribed or the socket closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_tg` (`watchlist:sources:tg`)
    /// - `watchlist_ranking_tg` (`watchlist:ranking:tg`)
    /// - `watchlist_tg_login_status` (`watchlist:tg_login_status`)
    /// - `watchlist_tg_chats` (`watchlist:tg_chats`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    /// - `WATCHLIST_RANKING`
    /// - `USER_TG_STATUS`
    /// - `WATCHLIST_TG_CHATS`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn enable_chats_bulk(
        &self,
        request: &EnableChatsBulkRequest,
        options: Option<RequestOptions>,
    ) -> Result<EnableChatsBulkResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/watchlist/manage/tg/chats/enable-bulk",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Synchronizes chats from the authenticated user's logged-in Telegram session and returns only chats newly discovered during this sync.
    ///
    /// ### Live updates
    ///
    /// Authenticated live subscriptions remain active until unsubscribed or the WebSocket closes. Subscribe to `watchlist:sources:tg` for `WATCHLIST_SOURCES` or `watchlist:ranking:tg` for `WATCHLIST_RANKING`; these topics accept optional livecursor parameters. Subscribe to `watchlist:tg_login_status` or `watchlist:tg_chats` for `USER_TG_STATUS` or `WATCHLIST_TG_CHATS` on the authenticated user's topic. For a specific chat, provide the required `chatId` in `watchlist:tg_chats:{chatId}:senders` or `watchlist:tg_chats:{chatId}:topics` to receive `WATCHLIST_TG_CHAT_SENDERS` or `WATCHLIST_TG_CHAT_TOPICS`. Unsubscribe with the `subId` returned in the subscribe acknowledgement.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_tg` (`watchlist:sources:tg`)
    /// - `watchlist_ranking_tg` (`watchlist:ranking:tg`)
    /// - `watchlist_tg_login_status` (`watchlist:tg_login_status`)
    /// - `watchlist_tg_chats` (`watchlist:tg_chats`)
    /// - `watchlist_tg_chat_senders` (`watchlist:tg_chats:{chatId}:senders`)
    /// - `watchlist_tg_chat_topics` (`watchlist:tg_chats:{chatId}:topics`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    /// - `WATCHLIST_RANKING`
    /// - `USER_TG_STATUS`
    /// - `WATCHLIST_TG_CHATS`
    /// - `WATCHLIST_TG_CHAT_SENDERS`
    /// - `WATCHLIST_TG_CHAT_TOPICS`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn sync_chats(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<SyncChatsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/watchlist/manage/tg/chats/sync",
                None,
                None,
                options,
            )
            .await
    }

    /// Disables the authenticated user's managed Telegram chat identified by `chatId` and returns the updated `TgManagedChat`. The disabled chat has `isEnabled: false` and `filter: null`.
    ///
    /// ### Live updates
    ///
    /// This authenticated mutation may publish updates to the authenticated user's `watchlist:sources:tg`, `watchlist:ranking:tg`, Telegram login-status, and Telegram chats topics. Active subscriptions may receive `WATCHLIST_SOURCES`, `WATCHLIST_RANKING`, `USER_TG_STATUS`, and `WATCHLIST_TG_CHATS` events; subscriptions remain active until unsubscribed or the connection closes, and the subscription acknowledgement's `subId` identifies the subscription to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_tg` (`watchlist:sources:tg`)
    /// - `watchlist_ranking_tg` (`watchlist:ranking:tg`)
    /// - `watchlist_tg_login_status` (`watchlist:tg_login_status`)
    /// - `watchlist_tg_chats` (`watchlist:tg_chats`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    /// - `WATCHLIST_RANKING`
    /// - `USER_TG_STATUS`
    /// - `WATCHLIST_TG_CHATS`
    ///
    /// # Arguments
    ///
    /// * `chat_id` - Telegram chat ID, which may be negative. It must be a chat you manage.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn disable_chat(
        &self,
        chat_id: i64,
        options: Option<RequestOptions>,
    ) -> Result<TgManagedChat, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/watchlist/manage/tg/chats/{}/disable", chat_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Enables tracking for the authenticated user's managed Telegram chat identified by `chatId` and returns its updated managed-chat state.
    ///
    /// ### Live updates
    ///
    /// After an authenticated WebSocket subscription, related live events may be emitted until unsubscribed or the socket closes. Subscribe to `watchlist:sources:tg`, `watchlist:ranking:tg`, `watchlist:tg_login_status`, and `watchlist:tg_chats`; these produce `WATCHLIST_SOURCES`, `WATCHLIST_RANKING`, `USER_TG_STATUS`, and `WATCHLIST_TG_CHATS` frames respectively. Use the subscription acknowledgement's `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_tg` (`watchlist:sources:tg`)
    /// - `watchlist_ranking_tg` (`watchlist:ranking:tg`)
    /// - `watchlist_tg_login_status` (`watchlist:tg_login_status`)
    /// - `watchlist_tg_chats` (`watchlist:tg_chats`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    /// - `WATCHLIST_RANKING`
    /// - `USER_TG_STATUS`
    /// - `WATCHLIST_TG_CHATS`
    ///
    /// # Arguments
    ///
    /// * `chat_id` - Telegram chat ID, which may be negative. It must be a chat you manage.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn enable_chat(
        &self,
        chat_id: i64,
        options: Option<RequestOptions>,
    ) -> Result<TgManagedChat, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/watchlist/manage/tg/chats/{}/enable", chat_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns the authenticated user's current filter configuration for the Telegram chat identified by `chatId`. The response includes message-inclusion flags and sender and topic restrictions; an empty restriction array means that category is unrestricted.
    ///
    /// ### Live updates
    ///
    /// Related live updates require an authenticated v2 WebSocket subscription to `watchlist:tg_chats`. The server may send `WATCHLIST_TG_CHATS` broadcast frames on the authenticated user's topic; unsubscribe with the subscription acknowledgement's `subId`, or close the connection to stop the stream.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_tg_chats` (`watchlist:tg_chats`)
    ///
    /// Related messages:
    /// - `WATCHLIST_TG_CHATS`
    ///
    /// # Arguments
    ///
    /// * `chat_id` - Telegram chat ID, which may be negative. It must be a chat you manage.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_filter(
        &self,
        chat_id: i64,
        options: Option<RequestOptions>,
    ) -> Result<TgChatFilterResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/watchlist/manage/tg/chats/{}/filter", chat_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Updates the supplied Telegram chat filter properties and returns the updated filter. Omitted or `null` properties preserve their current values; supplied `senders` or `topics` arrays replace the corresponding restriction, and empty arrays clear those restrictions.
    ///
    /// ### Live updates
    ///
    /// Authenticated subscriptions remain active until unsubscribed or the WebSocket connection closes. The server may emit `WATCHLIST_SOURCES`, `WATCHLIST_RANKING`, `USER_TG_STATUS`, and `WATCHLIST_TG_CHATS` events; filter-triggered background changes may appear after the HTTP response. Unsubscribe using the subscription acknowledgement's `subId`.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_tg` (`watchlist:sources:tg`)
    /// - `watchlist_ranking_tg` (`watchlist:ranking:tg`)
    /// - `watchlist_tg_login_status` (`watchlist:tg_login_status`)
    /// - `watchlist_tg_chats` (`watchlist:tg_chats`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    /// - `WATCHLIST_RANKING`
    /// - `USER_TG_STATUS`
    /// - `WATCHLIST_TG_CHATS`
    ///
    /// # Arguments
    ///
    /// * `chat_id` - Telegram chat ID, which may be negative. It must be a chat you manage.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn update_filter(
        &self,
        chat_id: i64,
        request: &UpdateTgChatFilterRequest,
        options: Option<RequestOptions>,
    ) -> Result<TgChatFilterResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("v2/watchlist/manage/tg/chats/{}/filter/update", chat_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns the complete sender catalog for an owned Telegram chat. Bearer authentication, chat ownership, and an active Telegram session are required.
    ///
    /// ### Live updates
    ///
    /// Authenticate and subscribe to `watchlist:tg_chats:{chatId}:senders` to receive live sender-catalog updates as `WATCHLIST_TG_CHAT_SENDERS` events. The catalog is in `data`; unsubscribe with the subscription acknowledgement's `subId`, or close the connection.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_tg_chat_senders` (`watchlist:tg_chats:{chatId}:senders`)
    ///
    /// Related messages:
    /// - `WATCHLIST_TG_CHAT_SENDERS`
    ///
    /// # Arguments
    ///
    /// * `chat_id` - Telegram chat ID, which may be negative. It must be a chat you manage.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_senders(
        &self,
        chat_id: i64,
        options: Option<RequestOptions>,
    ) -> Result<TgSendersResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/watchlist/manage/tg/chats/{}/senders", chat_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns the complete, non-paginated forum-topic catalog for a Telegram chat owned by the authenticated user. Requires a bearer token and a Telegram login; chats with no available forum topics return an empty `topics` array.
    ///
    /// ### Live updates
    ///
    /// Subscribe to `watchlist:tg_chats:{chatId}:topics` on the authenticated v2 WebSocket using the same numeric `chatId`. The stream emits `WATCHLIST_TG_CHAT_TOPICS` messages with the topic catalog in `data` and the subscribed topic in `topic`; it remains active until you unsubscribe or close the connection. Unsubscribe with the `subId` returned in the subscription acknowledgment.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_tg_chat_topics` (`watchlist:tg_chats:{chatId}:topics`)
    ///
    /// Related messages:
    /// - `WATCHLIST_TG_CHAT_TOPICS`
    ///
    /// # Arguments
    ///
    /// * `chat_id` - Telegram chat ID, which may be negative. It must be a chat you manage.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_topics(
        &self,
        chat_id: i64,
        options: Option<RequestOptions>,
    ) -> Result<TgTopicsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/watchlist/manage/tg/chats/{}/topics", chat_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Complete the authenticated user's Telegram login with the phone number used to start the login and the verification code Telegram sent. Include `cloudPassword` when Telegram requires two-step verification; otherwise omit it or set it to `null`. On success, the response returns the user's current Telegram login status.
    ///
    /// ### Live updates
    ///
    /// Authenticated WebSocket subscriptions related to this operation can stream `WATCHLIST_SOURCES`, `WATCHLIST_RANKING`, `USER_TG_STATUS`, `WATCHLIST_TG_CHATS`, `WATCHLIST_TG_CHAT_SENDERS`, and `WATCHLIST_TG_CHAT_TOPICS` events. Source and ranking streams use `watchlist:sources:tg` and `watchlist:ranking:tg`; user status and chat streams use authenticated user topics, while sender and topic streams require `chatId`. Streams remain active until unsubscribed or the WebSocket connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_tg` (`watchlist:sources:tg`)
    /// - `watchlist_ranking_tg` (`watchlist:ranking:tg`)
    /// - `watchlist_tg_login_status` (`watchlist:tg_login_status`)
    /// - `watchlist_tg_chats` (`watchlist:tg_chats`)
    /// - `watchlist_tg_chat_senders` (`watchlist:tg_chats:{chatId}:senders`)
    /// - `watchlist_tg_chat_topics` (`watchlist:tg_chats:{chatId}:topics`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    /// - `WATCHLIST_RANKING`
    /// - `USER_TG_STATUS`
    /// - `WATCHLIST_TG_CHATS`
    /// - `WATCHLIST_TG_CHAT_SENDERS`
    /// - `WATCHLIST_TG_CHAT_TOPICS`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn login_complete(
        &self,
        request: &TgLoginCompleteRequest,
        options: Option<RequestOptions>,
    ) -> Result<TgLoginCompleteResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/watchlist/manage/tg/login/complete",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Starts Telegram phone-number login for the authenticated account.
    ///
    /// ### Live updates
    ///
    /// Use an authenticated WebSocket subscription to receive asynchronous Telegram watchlist updates. All four subscriptions require authentication: subscribe to `watchlist:tg_login_status` for `USER_TG_STATUS` and `watchlist:tg_chats` for `WATCHLIST_TG_CHATS`; both emit on the authenticated `user:{userId}` topic. For a chat, subscribe to `watchlist:tg_chats:{chatId}:senders` for `WATCHLIST_TG_CHAT_SENDERS` or `watchlist:tg_chats:{chatId}:topics` for `WATCHLIST_TG_CHAT_TOPICS`, using the Telegram integer chat ID for `{chatId}`. Unsubscribe with the `subId` from the subscription acknowledgement, or subscriptions end when the WebSocket closes. Reclaiming another account’s invalid session logs that account out and publishes a logged-out Telegram state change for it.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_tg_login_status` (`watchlist:tg_login_status`)
    /// - `watchlist_tg_chats` (`watchlist:tg_chats`)
    /// - `watchlist_tg_chat_senders` (`watchlist:tg_chats:{chatId}:senders`)
    /// - `watchlist_tg_chat_topics` (`watchlist:tg_chats:{chatId}:topics`)
    ///
    /// Related messages:
    /// - `USER_TG_STATUS`
    /// - `WATCHLIST_TG_CHATS`
    /// - `WATCHLIST_TG_CHAT_SENDERS`
    /// - `WATCHLIST_TG_CHAT_TOPICS`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn login_start(
        &self,
        request: &TgLoginStartRequest,
        options: Option<RequestOptions>,
    ) -> Result<TgLoginStartResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/watchlist/manage/tg/login/start",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Requires a valid bearer access token. Returns whether the authenticated user's Telegram session is valid. `loggedIn` is `true` for a valid session and `false` when the session is invalid or no Telegram phone is configured.
    ///
    /// ### Live updates
    ///
    /// Live updates require an authenticated subscription to `watchlist:tg_login_status`, scoped to the authenticated user's `user:{userId}` topic. The server emits `USER_TG_STATUS` messages whose `data` contains the current `loggedIn` boolean. Updates continue until you unsubscribe or close the WebSocket; use the subscription acknowledgment's `subId` to cancel the subscription.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_tg_login_status` (`watchlist:tg_login_status`)
    ///
    /// Related messages:
    /// - `USER_TG_STATUS`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn login_status(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<TgLoginStatusResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/manage/tg/login/status",
                None,
                None,
                options,
            )
            .await
    }

    /// Logs out the authenticated user's Telegram session. Send a bearer token in the `Authorization` header; the request has no body. Returns 200 with `message: LOGOUT_SUCCESS` when the session is terminated or `message: NOT_LOGGED_IN` when no active session exists. Returns 400 when no Telegram phone is associated with the user.
    ///
    /// ### Live updates
    ///
    /// Authenticated subscriptions to the declared related topics may receive asynchronous full-state broadcasts until unsubscribed or the WebSocket connection closes. Related events are `WATCHLIST_SOURCES`, `WATCHLIST_RANKING`, `USER_TG_STATUS`, `WATCHLIST_TG_CHATS`, `WATCHLIST_TG_CHAT_SENDERS`, and `WATCHLIST_TG_CHAT_TOPICS`; each frame contains `topic`, `event`, `data`, and `meta`. Source and ranking events use their declared Telegram topics, user status and chat events use the authenticated user topic, and sender and topic events use per-chat topics. After logout completes, active sender catalog snapshots become `{ "senders": [] }`, active topic catalog snapshots become `{ "topics": [] }`, and the API publishes source and ranking refreshes along with private Telegram state changes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_tg` (`watchlist:sources:tg`)
    /// - `watchlist_ranking_tg` (`watchlist:ranking:tg`)
    /// - `watchlist_tg_login_status` (`watchlist:tg_login_status`)
    /// - `watchlist_tg_chats` (`watchlist:tg_chats`)
    /// - `watchlist_tg_chat_senders` (`watchlist:tg_chats:{chatId}:senders`)
    /// - `watchlist_tg_chat_topics` (`watchlist:tg_chats:{chatId}:topics`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    /// - `WATCHLIST_RANKING`
    /// - `USER_TG_STATUS`
    /// - `WATCHLIST_TG_CHATS`
    /// - `WATCHLIST_TG_CHAT_SENDERS`
    /// - `WATCHLIST_TG_CHAT_TOPICS`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn logout(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<TgLogoutResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/watchlist/manage/tg/logout",
                None,
                None,
                options,
            )
            .await
    }

    /// Adds a wallet to the caller's watchlist and returns the created source. Tracking the same wallet twice on one chain returns 409, and a blacklisted wallet returns 403.
    ///
    /// ### Live updates
    ///
    /// After a successful wallet commit, an authenticated v2 WebSocket subscription may receive full-state updates on `watchlist:sources:wallets` (`WATCHLIST_SOURCES`) and `watchlist:ranking:wallets` (`WATCHLIST_RANKING`). Both topics accept optional `startCursor` and `endCursor` live-window parameters. Subscriptions remain active until unsubscribed or the connection closes; use the subscribe acknowledgement `subId` to unsubscribe. Broadcast frames contain `topic`, `event`, `data`, and `meta`.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_wallets` (`watchlist:sources:wallets`)
    /// - `watchlist_ranking_wallets` (`watchlist:ranking:wallets`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    /// - `WATCHLIST_RANKING`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create_wallet(
        &self,
        request: &CreateWalletSourceRequest,
        options: Option<RequestOptions>,
    ) -> Result<WalletSourceIdentity, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/watchlist/manage/wallets/create",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Adds up to 50 wallets to the authenticated user's watchlist and returns an outcome for each input.
    ///
    /// ### Live updates
    ///
    /// After subscribing over an authenticated WebSocket, `watchlist:sources:wallets` emits `WATCHLIST_SOURCES` full-state frames with `WatchlistSourcesResponse` data, and `watchlist:ranking:wallets` emits `WATCHLIST_RANKING` full-state frames with `WatchlistRankingResponse` data. Both streams continue until you unsubscribe or the connection closes; use the acknowledgement's `subId` to unsubscribe. Request-derived topic parameters are forwarded when present, while `null` or omitted values are not sent. Sources accepts `startCursor`, `endCursor`, and case-insensitive `search`. Ranking accepts those cursors plus `timeframe` (`1d`, `3d`, `7d`, or `30d`, default `30d`), `winRatePctMin`/`Max` in percentage points, `totalCallsMin`/`Max`, `rankBy` (`performanceScore`, `winRatePct`, `totalCalls`, `averageMultiplier`, or `highestMultiplier`, default `performanceScore`), `orderBy` (`asc` or `desc`, default `desc`), and `performanceScoreMin`/`Max`. `startCursor` requires `endCursor`, and invalid topic cursors are rejected; cursors are opaque.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_wallets` (`watchlist:sources:wallets`)
    /// - `watchlist_ranking_wallets` (`watchlist:ranking:wallets`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    /// - `WATCHLIST_RANKING`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create_wallets_bulk(
        &self,
        request: &CreateWalletSourceBulkRequest,
        options: Option<RequestOptions>,
    ) -> Result<CreateWalletSourceBulkResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/watchlist/manage/wallets/create-bulk",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Requires a bearer token and removes the specified wallet from the authenticated user's watchlist.
    ///
    /// ### Live updates
    ///
    /// Authenticated subscriptions to `watchlist:sources:wallets` and `watchlist:ranking:wallets` may receive updated full-state data after the deletion commits. Handle `WATCHLIST_SOURCES` and `WATCHLIST_RANKING` broadcast frames, including their live-window metadata; updates are sent to matching subscribed windows until you unsubscribe or close the WebSocket.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_wallets` (`watchlist:sources:wallets`)
    /// - `watchlist_ranking_wallets` (`watchlist:ranking:wallets`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    /// - `WATCHLIST_RANKING`
    ///
    /// # Arguments
    ///
    /// * `wallet_id` - Identifier of the tracked wallet to remove. It must be owned by you.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn delete_wallet(
        &self,
        wallet_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeleteWalletResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/watchlist/manage/wallets/{}/delete", wallet_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns a cursor-paginated ranking of watchlist sources visible to the caller. Anonymous callers receive public caller sources; authenticated callers may also receive Telegram, list, and tracked-wallet sources. By default, results cover `30d` and are ranked by `performanceScore` in descending order. Use the filters, `rankBy`, and `orderBy` to customize the ranking, and pass `nextCursor` as `cursor` to continue.
    ///
    /// ### Live updates
    ///
    /// While subscribed to `watchlist:ranking:all`, receive full `WatchlistRankingResponse` snapshots in `WATCHLIST_RANKING` broadcast frames. Ranking windows normally refresh every ten minutes and may refresh earlier after relevant authenticated watchlist-source commits. Raw call and price facts do not emit ranking frames. Unsubscribing or closing the connection ends the subscription.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_ranking_all` (`watchlist:ranking:all`)
    ///
    /// Related messages:
    /// - `WATCHLIST_RANKING`
    ///
    /// # Arguments
    ///
    /// * `timeframe` - Window the ranking statistics are measured over. Defaults to `30d`.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 15 rows.
    /// * `win_rate_pct_min` - Inclusive minimum win rate over the timeframe. Omit it for no minimum.
    /// * `win_rate_pct_max` - Inclusive maximum win rate over the timeframe. Omit it for no maximum.
    /// * `total_calls_min` - Inclusive minimum calls over the timeframe. Sources with no calls in the timeframe are always left out.
    /// * `total_calls_max` - Inclusive maximum calls over the timeframe. Omit it for no maximum.
    /// * `rank_by` - Metric to rank by. Defaults to `performanceScore`.
    /// * `order_by` - Direction to sort the `rankBy` metric in. Defaults to `desc`.
    /// * `performance_score_min` - Inclusive minimum overall performance score. It uses the overall score, not the timeframe score in the response.
    /// * `performance_score_max` - Inclusive maximum overall performance score. It uses the overall score, not the timeframe score in the response.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_ranking_all(
        &self,
        request: &GetRankingAllQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistRankingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/ranking/all",
                None,
                QueryBuilder::new()
                    .serialize("timeframe", request.timeframe.clone())
                    .string("cursor", request.cursor.clone())
                    .float("winRatePctMin", request.win_rate_pct_min.clone())
                    .float("winRatePctMax", request.win_rate_pct_max.clone())
                    .int("totalCallsMin", request.total_calls_min.clone())
                    .int("totalCallsMax", request.total_calls_max.clone())
                    .serialize("rankBy", request.rank_by.clone())
                    .serialize("orderBy", request.order_by.clone())
                    .int("performanceScoreMin", request.performance_score_min.clone())
                    .int("performanceScoreMax", request.performance_score_max.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns a cursor-paginated performance ranking of public callers for the selected timeframe. No authentication is required; a bearer token is accepted but does not change the result. Optional filters limit results by win rate, total calls, and performance score.
    ///
    /// ### Live updates
    ///
    /// Subscribe to `watchlist:ranking:callers` to receive full-ranking `WATCHLIST_RANKING` snapshots. Updates normally arrive every ten minutes, with earlier refreshes possible after caller-source changes; raw call and price updates do not emit ranking messages. Delivery continues until unsubscribed or the WebSocket connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_ranking_callers` (`watchlist:ranking:callers`)
    ///
    /// Related messages:
    /// - `WATCHLIST_RANKING`
    ///
    /// # Arguments
    ///
    /// * `timeframe` - Window the ranking statistics are measured over. Defaults to `30d`.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 15 rows.
    /// * `win_rate_pct_min` - Inclusive minimum win rate over the timeframe. Omit it for no minimum.
    /// * `win_rate_pct_max` - Inclusive maximum win rate over the timeframe. Omit it for no maximum.
    /// * `total_calls_min` - Inclusive minimum calls over the timeframe. Sources with no calls in the timeframe are always left out.
    /// * `total_calls_max` - Inclusive maximum calls over the timeframe. Omit it for no maximum.
    /// * `rank_by` - Metric to rank by. Defaults to `performanceScore`.
    /// * `order_by` - Direction to sort the `rankBy` metric in. Defaults to `desc`.
    /// * `performance_score_min` - Inclusive minimum overall performance score. It uses the overall score, not the timeframe score in the response.
    /// * `performance_score_max` - Inclusive maximum overall performance score. It uses the overall score, not the timeframe score in the response.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_caller_ranking(
        &self,
        request: &GetCallerRankingQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistRankingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/ranking/callers",
                None,
                QueryBuilder::new()
                    .serialize("timeframe", request.timeframe.clone())
                    .string("cursor", request.cursor.clone())
                    .float("winRatePctMin", request.win_rate_pct_min.clone())
                    .float("winRatePctMax", request.win_rate_pct_max.clone())
                    .int("totalCallsMin", request.total_calls_min.clone())
                    .int("totalCallsMax", request.total_calls_max.clone())
                    .serialize("rankBy", request.rank_by.clone())
                    .serialize("orderBy", request.order_by.clone())
                    .int("performanceScoreMin", request.performance_score_min.clone())
                    .int("performanceScoreMax", request.performance_score_max.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Read caller performance for one integration on the organization host. No user session is required. Each item has an INTEGRATION source and the current caller and integration identities. Pages contain at most 15 items; use `nextCursor` or `prevCursor` when present. timeframe defaults to 30d. Ranking defaults to `performanceScore` descending; when both `rankBy` and `orderBy` are omitted, callers associated with the requesting user's bots are placed first. Supplying either sort parameter disables this bot priority. An integration with no callers or no matching ranking results returns an empty items array. The related WebSocket topic sends the complete integration ranking window.
    ///
    /// ### Live updates
    ///
    /// The integration ranking window is observed every ten minutes while subscribed.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_ranking_integration` (`watchlist:ranking:integrations:{integrationId}`)
    ///
    /// Related messages:
    /// - `WATCHLIST_RANKING`
    ///
    /// # Arguments
    ///
    /// * `integration_id` - Custom integration ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_integration_ranking(
        &self,
        integration_id: &str,
        request: &GetIntegrationRankingQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CustomSignalWatchlistRankingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/watchlist/ranking/integrations/{}", integration_id),
                None,
                QueryBuilder::new()
                    .serialize("timeframe", request.timeframe.clone())
                    .string("cursor", request.cursor.clone())
                    .float("winRatePctMin", request.win_rate_pct_min.clone())
                    .float("winRatePctMax", request.win_rate_pct_max.clone())
                    .int("totalCallsMin", request.total_calls_min.clone())
                    .int("totalCallsMax", request.total_calls_max.clone())
                    .serialize("rankBy", request.rank_by.clone())
                    .serialize("orderBy", request.order_by.clone())
                    .int("performanceScoreMin", request.performance_score_min.clone())
                    .int("performanceScoreMax", request.performance_score_max.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Read performance for one caller in the selected integration on the organization host. No user session is required. Both IDs must belong to this organization, and the caller must belong to the integration. The response contains zero or one item with an INTEGRATION source. All ranking query filters and pagination apply; they can produce an empty items array. timeframe defaults to 30d. The related WebSocket topic sends the complete integration ranking window, which can include other callers.
    ///
    /// ### Live updates
    ///
    /// This caller read is followed through the complete integration ranking window. WATCHLIST_RANKING emits the full integration ranking, not one caller row.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_ranking_integration` (`watchlist:ranking:integrations:{integrationId}`)
    ///
    /// Related messages:
    /// - `WATCHLIST_RANKING`
    ///
    /// # Arguments
    ///
    /// * `integration_id` - Custom integration ID
    /// * `caller_id` - Opaque custom caller ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_integration_caller_ranking(
        &self,
        integration_id: &str,
        caller_id: &str,
        request: &GetIntegrationCallerRankingQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CustomSignalWatchlistCallerRankingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "v2/watchlist/ranking/integrations/{}/{}",
                    integration_id, caller_id
                ),
                None,
                QueryBuilder::new()
                    .serialize("timeframe", request.timeframe.clone())
                    .string("cursor", request.cursor.clone())
                    .float("winRatePctMin", request.win_rate_pct_min.clone())
                    .float("winRatePctMax", request.win_rate_pct_max.clone())
                    .int("totalCallsMin", request.total_calls_min.clone())
                    .int("totalCallsMax", request.total_calls_max.clone())
                    .serialize("rankBy", request.rank_by.clone())
                    .serialize("orderBy", request.order_by.clone())
                    .int("performanceScoreMin", request.performance_score_min.clone())
                    .int("performanceScoreMax", request.performance_score_max.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns a cursor-paginated ranking of the authenticated user's saved lists for a selected timeframe, with optional metric filters and ranking options.
    ///
    /// ### Live updates
    ///
    /// Subscribe with authentication to `watchlist:ranking:lists` to receive full saved-list ranking snapshots as `WATCHLIST_RANKING` messages. Snapshots normally refresh every ten minutes and may refresh sooner after saved-list source changes; individual call or price updates do not emit ranking messages. Unsubscribe or close the connection to stop delivery.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_ranking_lists` (`watchlist:ranking:lists`)
    ///
    /// Related messages:
    /// - `WATCHLIST_RANKING`
    ///
    /// # Arguments
    ///
    /// * `timeframe` - Window the ranking statistics are measured over. Defaults to `30d`.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 15 rows.
    /// * `win_rate_pct_min` - Inclusive minimum win rate over the timeframe. Omit it for no minimum.
    /// * `win_rate_pct_max` - Inclusive maximum win rate over the timeframe. Omit it for no maximum.
    /// * `total_calls_min` - Inclusive minimum calls over the timeframe. Sources with no calls in the timeframe are always left out.
    /// * `total_calls_max` - Inclusive maximum calls over the timeframe. Omit it for no maximum.
    /// * `rank_by` - Metric to rank by. Defaults to `performanceScore`.
    /// * `order_by` - Direction to sort the `rankBy` metric in. Defaults to `desc`.
    /// * `performance_score_min` - Inclusive minimum overall performance score. It uses the overall score, not the timeframe score in the response.
    /// * `performance_score_max` - Inclusive maximum overall performance score. It uses the overall score, not the timeframe score in the response.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_list_ranking(
        &self,
        request: &GetListRankingQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistRankingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/ranking/lists",
                None,
                QueryBuilder::new()
                    .serialize("timeframe", request.timeframe.clone())
                    .string("cursor", request.cursor.clone())
                    .float("winRatePctMin", request.win_rate_pct_min.clone())
                    .float("winRatePctMax", request.win_rate_pct_max.clone())
                    .int("totalCallsMin", request.total_calls_min.clone())
                    .int("totalCallsMax", request.total_calls_max.clone())
                    .serialize("rankBy", request.rank_by.clone())
                    .serialize("orderBy", request.order_by.clone())
                    .int("performanceScoreMin", request.performance_score_min.clone())
                    .int("performanceScoreMax", request.performance_score_max.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns an authenticated, cursor-paginated ranking of Telegram watchlist sources. Filter results by timeframe and source metrics, and sort them by the selected ranking metric.
    ///
    /// ### Live updates
    ///
    /// An authenticated subscription to `watchlist:ranking:tg` streams complete ranking windows as `WATCHLIST_RANKING` events until you unsubscribe or close the connection. Events carry data shaped like `WatchlistRankingResponse`; raw call and price updates do not emit ranking events. Windows are sent about every ten minutes and may refresh earlier after source commits.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_ranking_tg` (`watchlist:ranking:tg`)
    ///
    /// Related messages:
    /// - `WATCHLIST_RANKING`
    ///
    /// # Arguments
    ///
    /// * `timeframe` - Window the ranking statistics are measured over. Defaults to `30d`.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 15 rows.
    /// * `win_rate_pct_min` - Inclusive minimum win rate over the timeframe. Omit it for no minimum.
    /// * `win_rate_pct_max` - Inclusive maximum win rate over the timeframe. Omit it for no maximum.
    /// * `total_calls_min` - Inclusive minimum calls over the timeframe. Sources with no calls in the timeframe are always left out.
    /// * `total_calls_max` - Inclusive maximum calls over the timeframe. Omit it for no maximum.
    /// * `rank_by` - Metric to rank by. Defaults to `performanceScore`.
    /// * `order_by` - Direction to sort the `rankBy` metric in. Defaults to `desc`.
    /// * `performance_score_min` - Inclusive minimum overall performance score. It uses the overall score, not the timeframe score in the response.
    /// * `performance_score_max` - Inclusive maximum overall performance score. It uses the overall score, not the timeframe score in the response.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_tg_ranking(
        &self,
        request: &GetTgRankingQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistRankingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/ranking/tg",
                None,
                QueryBuilder::new()
                    .serialize("timeframe", request.timeframe.clone())
                    .string("cursor", request.cursor.clone())
                    .float("winRatePctMin", request.win_rate_pct_min.clone())
                    .float("winRatePctMax", request.win_rate_pct_max.clone())
                    .int("totalCallsMin", request.total_calls_min.clone())
                    .int("totalCallsMax", request.total_calls_max.clone())
                    .serialize("rankBy", request.rank_by.clone())
                    .serialize("orderBy", request.order_by.clone())
                    .int("performanceScoreMin", request.performance_score_min.clone())
                    .int("performanceScoreMax", request.performance_score_max.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns a cursor-paginated ranking of the authenticated user's tracked wallets. Use the optional parameters to select the timeframe, ranking metric, sort direction, and win-rate, total-call, or performance-score filters. Requires a Bearer token.
    ///
    /// ### Live updates
    ///
    /// Authenticated subscribers to `watchlist:ranking:wallets` receive complete wallet-ranking responses in `WATCHLIST_RANKING` frames. Ranking windows refresh approximately every ten minutes and may refresh earlier after source commits; the stream ends when unsubscribed or when the connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_ranking_wallets` (`watchlist:ranking:wallets`)
    ///
    /// Related messages:
    /// - `WATCHLIST_RANKING`
    ///
    /// # Arguments
    ///
    /// * `timeframe` - Window the ranking statistics are measured over. Defaults to `30d`.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 15 rows.
    /// * `win_rate_pct_min` - Inclusive minimum win rate over the timeframe. Omit it for no minimum.
    /// * `win_rate_pct_max` - Inclusive maximum win rate over the timeframe. Omit it for no maximum.
    /// * `total_calls_min` - Inclusive minimum calls over the timeframe. Sources with no calls in the timeframe are always left out.
    /// * `total_calls_max` - Inclusive maximum calls over the timeframe. Omit it for no maximum.
    /// * `rank_by` - Metric to rank by. Defaults to `performanceScore`.
    /// * `order_by` - Direction to sort the `rankBy` metric in. Defaults to `desc`.
    /// * `performance_score_min` - Inclusive minimum overall performance score. It uses the overall score, not the timeframe score in the response.
    /// * `performance_score_max` - Inclusive maximum overall performance score. It uses the overall score, not the timeframe score in the response.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_wallet_ranking(
        &self,
        request: &GetWalletRankingQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistRankingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/ranking/wallets",
                None,
                QueryBuilder::new()
                    .serialize("timeframe", request.timeframe.clone())
                    .string("cursor", request.cursor.clone())
                    .float("winRatePctMin", request.win_rate_pct_min.clone())
                    .float("winRatePctMax", request.win_rate_pct_max.clone())
                    .int("totalCallsMin", request.total_calls_min.clone())
                    .int("totalCallsMax", request.total_calls_max.clone())
                    .serialize("rankBy", request.rank_by.clone())
                    .serialize("orderBy", request.order_by.clone())
                    .int("performanceScoreMin", request.performance_score_min.clone())
                    .int("performanceScoreMax", request.performance_score_max.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the first ranking page for the selected source and timeframe. `callers` is public. `tg`, `lists`, and `wallets` require a bearer token (401 without one), and the id must identify an active source owned by the caller (404 otherwise).
    ///
    /// ### Live updates
    ///
    /// Subscribe to `watchlist:ranking:callers`, `watchlist:ranking:tg`, `watchlist:ranking:lists`, or `watchlist:ranking:wallets` according to `source`; the `tg`, `lists`, and `wallets` topics require authentication. Each subscription emits complete family ranking windows as `WATCHLIST_RANKING` frames approximately every ten minutes, not just the ranking for the requested `{id}`. Unsubscribe with the `subId` from the subscription acknowledgement; frames stop after unsubscribe or WebSocket connection close.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_ranking_callers` (`watchlist:ranking:callers`)
    /// - `watchlist_ranking_tg` (`watchlist:ranking:tg`)
    /// - `watchlist_ranking_lists` (`watchlist:ranking:lists`)
    /// - `watchlist_ranking_wallets` (`watchlist:ranking:wallets`)
    ///
    /// Related messages:
    /// - `WATCHLIST_RANKING`
    ///
    /// # Arguments
    ///
    /// * `source` - Family the source belongs to. `callers` is public; `tg`, `lists`, and `wallets` need a token and must be owned by you.
    /// * `id` - Identifier of the source, which is a caller ID for `callers` and a UUID otherwise.
    /// * `timeframe` - Window the ranking statistics are measured over. Defaults to `30d`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_ranking_by_id(
        &self,
        source: &str,
        id: &str,
        request: &GetRankingByIdQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistRankingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/watchlist/ranking/{}/{}", source, id),
                None,
                QueryBuilder::new()
                    .serialize("timeframe", request.timeframe.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns a paginated source catalog. Anonymous callers receive public caller sources; authenticated callers also receive their Telegram, saved-list, and wallet sources. Optionally filter by a case-insensitive source-name substring and use the opaque cursor to continue pagination.
    ///
    /// ### Live updates
    ///
    /// Subscribe to watchlist:sources:all for live full-state source-catalog updates. Authenticated subscribers receive their user-scoped Telegram, saved-list, and wallet sources. You may provide `startCursor`, `endCursor`, and search in the subscription parameters. Each update is a WATCHLIST_SOURCES frame with the catalog in data, plus topic, event, and live-window metadata; the subscription ends when unsubscribed or the WebSocket closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_all` (`watchlist:sources:all`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    ///
    /// # Arguments
    ///
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 15 sources.
    /// * `search` - Case-insensitive substring of the name to match. Omit it for no filter.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_sources_all(
        &self,
        request: &GetSourcesAllQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistSourcesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/sources/all",
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .string("search", request.search.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the public, cursor-paginated catalog of caller sources. Optionally filter by a case-insensitive literal substring of the source name with `search`, and use `cursor` to retrieve subsequent pages.
    ///
    /// ### Live updates
    ///
    /// Subscribe to the public v2 WebSocket topic `watchlist:sources:callers` to receive `WATCHLIST_SOURCES` full-state frames. Each frame contains the current caller-source catalog in `data` and live-cursor metadata in `meta`; the subscription remains active until unsubscribed or the connection closes. Optional parameters are `startCursor`, `endCursor`, and `search`; `startCursor` requires `endCursor`.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_callers` (`watchlist:sources:callers`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    ///
    /// # Arguments
    ///
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 15 sources.
    /// * `search` - Case-insensitive substring of the name to match. Omit it for no filter.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_caller_sources(
        &self,
        request: &GetCallerSourcesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistSourcesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/sources/callers",
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .string("search", request.search.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Read custom-signal calls from one caller on the organization host. No user session is required. Use the caller ID from the integration caller catalog. Supply call filters as separate query parameters. `metaFilter` follows the same rules as the integration feed. `callerMeta` contains `integrationId` and the custom values stored with each call. Pages contain at most 20 calls, newest acceptance time first, then descending call UUID. Omit cursor or send an empty cursor for the first page. Reuse cursors only with the same organization, caller, and filters. Cursor snapshots expire 120 seconds after creation; after an expiry error (400), restart without a cursor.
    ///
    /// ### Live updates
    ///
    /// The complete caller feed is emitted as a WATCHLIST_FEED replacement-state window. Build the topic with `callerId` from this path and `integrationId` from the selected caller source identity.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_integrations_id_caller` (`watchlist:integrations:{integrationId}:{callerId}`)
    ///
    /// Related messages:
    /// - `WATCHLIST_FEED`
    ///
    /// # Arguments
    ///
    /// * `caller_id` - Opaque custom caller ID
    /// * `min_price` - Minimum current token price in USD, as a decimal query string.
    /// * `max_price` - Maximum current token price in USD, as a decimal query string.
    /// * `min_multiplier` - Minimum since-call all-time-high market-cap multiplier, as a decimal query string.
    /// * `max_multiplier` - Maximum since-call all-time-high market-cap multiplier, as a decimal query string.
    /// * `min_marketcap` - Minimum current token market capitalization in USD, as a decimal query string.
    /// * `max_marketcap` - Maximum current token market capitalization in USD, as a decimal query string.
    /// * `chains` - Chains to include. Accepts bracketed, repeated, and CSV `chains` values.
    /// * `cursor` - Opaque cursor from this feed with the same filters. Omit for the first page.
    /// * `meta_filter` - JSON-text predicate array for this integration's historical filterable fields. All predicates must match. URL-encode once; numbers and booleans remain JSON values. Example: [{"field":"followers","op":"gte","value":1500},{"field":"tags","op":"containsAll","value":["research","momentum"]}]. Omit or use [] for no metadata filter. At most 32 predicates and 8192 bytes.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_integration_caller_feed(
        &self,
        caller_id: &str,
        request: &GetIntegrationCallerFeedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CustomSignalWatchlistFeedResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/watchlist/sources/integrations/{}/feed", caller_id),
                None,
                QueryBuilder::new()
                    .string("minPrice", request.min_price.clone())
                    .string("maxPrice", request.max_price.clone())
                    .string("minMultiplier", request.min_multiplier.clone())
                    .string("maxMultiplier", request.max_multiplier.clone())
                    .string("minMarketcap", request.min_marketcap.clone())
                    .string("maxMarketcap", request.max_marketcap.clone())
                    .serialize_array("chains", request.chains.clone())
                    .string("cursor", request.cursor.clone())
                    .string("metaFilter", request.meta_filter.clone())
                    .build(),
                options,
            )
            .await
    }

    /// List callers from one integration on the organization host. No user session is required. Every source has type INTEGRATION. Its id is the caller UUID used in caller feed and ranking routes; `integrationId` is the integration UUID. Search is a trimmed Unicode case-insensitive literal substring of the caller name; blank search is unrestricted. Pages contain at most 15 callers, newest creation time first, then descending caller ID. Pass `nextCursor` with the same organization, integration, and normalized search. Without a matching user session, automation has `hasBot` `false` and no bots.
    ///
    /// # Arguments
    ///
    /// * `integration_id` - Custom integration ID
    /// * `search` - Trimmed Unicode case-insensitive literal substring search.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_integration_callers(
        &self,
        integration_id: &str,
        request: &GetIntegrationCallersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CustomSignalWatchlistSourcesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/watchlist/sources/integrations/{}", integration_id),
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .string("search", request.search.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the authenticated user's active saved-list sources, including each source's editable token filter. Use `search` to filter source names and `cursor` to paginate.
    ///
    /// ### Live updates
    ///
    /// Authenticate and subscribe to `watchlist:sources:lists` for live saved-list source-catalog updates. The server sends full-state `WATCHLIST_SOURCES` messages containing the current catalog and live-window metadata; the subscription remains active until unsubscribed or the WebSocket closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_lists` (`watchlist:sources:lists`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    ///
    /// # Arguments
    ///
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 15 sources.
    /// * `search` - Case-insensitive substring of the name to match. Omit it for no filter.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_list_sources(
        &self,
        request: &GetListSourcesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistSourcesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/sources/lists",
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .string("search", request.search.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns distinct Telegram sender ID/name pairs from the authenticated user's recorded token-call activity. Use the sender IDs as `tgSenders` values in a saved watchlist `TokenSourceFilter`.
    ///
    /// # Arguments
    ///
    /// * `search` - Case-insensitive substring of the sender name to match. Omit it for no filter.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_sources_senders(
        &self,
        request: &GetSourcesSendersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TgSendersResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/sources/senders",
                None,
                QueryBuilder::new()
                    .string("search", request.search.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the authenticated user's active Telegram source catalog. Use `search` to filter chat names and `cursor` to paginate through the results.
    ///
    /// ### Live updates
    ///
    /// Authenticate the WebSocket connection before subscribing to `watchlist:sources:tg` for Telegram source-catalog snapshots. Optional `startCursor`, `endCursor`, and `search` parameters configure the subscription; omit `null` or absent values, and provide `endCursor` whenever `startCursor` is supplied. Each `WATCHLIST_SOURCES` event carries the same source-catalog response shape as the HTTP endpoint in `data`. The subscription remains active until unsubscribed or the WebSocket connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_tg` (`watchlist:sources:tg`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    ///
    /// # Arguments
    ///
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 15 sources.
    /// * `search` - Case-insensitive substring of the chat name to match. Wildcards match literally. Omit it for no filter.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_tg_sources(
        &self,
        request: &GetTgSourcesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistSourcesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/sources/tg",
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .string("search", request.search.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Labeled Pump.fun and Fomo accounts that can be added to a list as members. An author appears here whether or not they have posted yet; the source id is their wallet address. Static: it changes only when the wallet-label import runs, so it has no WebSocket topic.
    ///
    /// # Arguments
    ///
    /// * `search` - Optional case-insensitive substring to match against the source name.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_thesis_sources(
        &self,
        request: &GetThesisSourcesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistSourcesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/sources/theses",
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .string("search", request.search.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Requires Bearer authentication. Lists the authenticated user's active wallet sources, optionally filtered by a case-insensitive substring of the wallet name.
    ///
    /// ### Live updates
    ///
    /// Authenticated live stream for wallet-source catalog snapshots. Subscribe to `watchlist:sources:wallets`; optionally provide `from` with `startCursor`, `endCursor`, or `search`. Messages use event `WATCHLIST_SOURCES` and contain the catalog in `data` plus live-window metadata in `meta`. Keep the subscription active until you unsubscribe or close the connection, and use the subscription acknowledgement's `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_sources_wallets` (`watchlist:sources:wallets`)
    ///
    /// Related messages:
    /// - `WATCHLIST_SOURCES`
    ///
    /// # Arguments
    ///
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 15 sources.
    /// * `search` - Case-insensitive substring of the name to match. Omit it for no filter.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_wallet_sources(
        &self,
        request: &GetWalletSourcesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistSourcesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/sources/wallets",
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .string("search", request.search.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns recent token-call records for the selected source. The `callers` source family is public; `tg`, `lists`, and `wallets` require authentication and ownership of the source ID, and non-owned sources return 404. Results use cursor pagination.
    ///
    /// ### Live updates
    ///
    /// Subscribe to the matching watchlist topic to receive `WATCHLIST_CALL` messages containing updated feed rows. The stream remains active until you unsubscribe or the connection closes; caller topics are public, while TG, list, and wallet topics require authentication.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_callers` (`watchlist:callers`)
    /// - `watchlist_tg` (`watchlist:tg`)
    /// - `watchlist_lists` (`watchlist:lists`)
    /// - `watchlist_wallets` (`watchlist:wallets`)
    ///
    /// Related messages:
    /// - `WATCHLIST_CALL`
    ///
    /// # Arguments
    ///
    /// * `source` - Family the source belongs to. `callers` is public; `tg`, `lists`, and `wallets` need a token and must be owned by you.
    /// * `id` - Identifier of the source, which is a caller ID for `callers` and a UUID otherwise.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. It is tied to the filters it was issued with.
    /// * `min_price` - Inclusive minimum current token price in USD. Omit it for no minimum.
    /// * `max_price` - Inclusive maximum current token price in USD. Omit it for no maximum.
    /// * `min_multiplier` - Inclusive minimum multiplier of the token's high since the call. Omit it for no minimum.
    /// * `max_multiplier` - Inclusive maximum multiplier of the token's high since the call. Omit it for no maximum.
    /// * `min_marketcap` - Inclusive minimum current token market cap in USD. Omit it for no minimum.
    /// * `max_marketcap` - Inclusive maximum current token market cap in USD. Omit it for no maximum.
    /// * `chains` - Only return calls on these chains. Omit it to include every chain.
    /// * `swap_type` - Only return calls in this direction. Omit it to include both.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_source_id_feed(
        &self,
        source: &str,
        id: &str,
        request: &GetSourceIdFeedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistFeedResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/watchlist/sources/{}/{}/feed", source, id),
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .string("minPrice", request.min_price.clone())
                    .string("maxPrice", request.max_price.clone())
                    .string("minMultiplier", request.min_multiplier.clone())
                    .string("maxMultiplier", request.max_multiplier.clone())
                    .string("minMarketcap", request.min_marketcap.clone())
                    .string("maxMarketcap", request.max_marketcap.clone())
                    .serialize_array("chains", request.chains.clone())
                    .serialize("swapType", request.swap_type.clone())
                    .build(),
                options,
            )
            .await
    }
}
