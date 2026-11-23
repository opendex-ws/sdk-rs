use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct ScannerV2Client {
    pub http_client: HttpClient,
}

impl ScannerV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns one current catalog view with asset identity, an avatar image ID, the
    /// preferred variant, and every available variant. Statistics and market data are not included.
    /// Results keep catalog order and are not
    /// paginated. Send the returned ETag in `If-None-Match` to avoid downloading an unchanged view.
    /// Only `SOL` (Solana) is supported. Chain names are case-sensitive; other values return 404.
    ///
    /// # Arguments
    ///
    /// * `chain_name` - Chain name. Only SOL (Solana) is supported, case-sensitive. Other values return 404.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn all(
        &self,
        chain_name: &str,
        options: Option<RequestOptions>,
    ) -> Result<ScannerCollectionsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/scanner/collections/{}", chain_name),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns the same asset shape as the complete catalog, filtered to the selected collection.
    /// Results keep catalog order and are not paginated. Send the returned ETag in `If-None-Match`
    /// to avoid downloading an unchanged category view.
    /// Only `SOL` (Solana) is supported. Chain names are case-sensitive; other values return 404.
    ///
    /// # Arguments
    ///
    /// * `chain_name` - Chain name. Only SOL (Solana) is supported, case-sensitive. Other values return 404.
    /// * `category` - Collection slug: crypto, currencies, treasuries, etfs, metals, or stocks
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn by_category(
        &self,
        chain_name: &str,
        category: &ScannerCollectionCategory,
        options: Option<RequestOptions>,
    ) -> Result<ScannerCollectionsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/scanner/collections/{}/{}", chain_name, category),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns market totals and breakdowns by chain, launchpad, DEX, and trading platform
    /// for 5m, 1h, 6h, and 24h. Percentage changes compare the preceding equal period.
    /// Returns 503 while the required history is unavailable.
    ///
    /// ### Live updates
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `scanner_stats` (`scanner:stats`)
    ///
    /// Related messages:
    /// - `SCANNER_OVERVIEW`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn stats(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<MarketOverviewResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/scanner/stats", None, None, options)
            .await
    }

    /// Lists scanner tokens matching the supplied filters. Authentication is optional. Results include token data, scanner statistics, and opaque cursor-pagination fields; send `nextCursor` unchanged as `cursor` with the same effective filters and sorting settings to request the next page.
    ///
    /// ### Live updates
    ///
    /// Subscribe to the `scanner:tokens` topic with optional scanner filters to receive `SCANNER_TOKENS` snapshots and `SCANNER_UPDATE` token-list updates. Frames use the subscribed topic and place the payload in `data`; use `meta.windowId` to distinguish concurrent subscriptions. The stream continues until you unsubscribe with the acknowledgement `subId` or close the WebSocket.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `scanner_tokens` (`scanner:tokens`)
    ///
    /// Related messages:
    /// - `SCANNER_TOKENS`
    /// - `SCANNER_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn scanner_tokens(
        &self,
        request: &ScannerTokensRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/scanner/tokens",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns recently launched tokens matching the supplied filters. Send a required JSON object with optional controls. By default, results are ranked by age in descending order over a 24H activity window; explicit `rankBy` and `orderBy` values take precedence. Use `nextCursor` as `cursor` to fetch the next page. Anonymous access is supported, and a bearer token may also be provided.
    ///
    /// ### Live updates
    ///
    /// Related live updates are available on the `scanner:tokens` WebSocket topic. Subscribe with parameters derived from this request to receive `SCANNER_TOKENS` full snapshots and `SCANNER_UPDATE` messages containing token updates until you unsubscribe or close the connection. Use the subscription acknowledgement's `subId` to unsubscribe and `meta.windowId` to distinguish concurrent subscriptions.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `scanner_tokens` (`scanner:tokens`)
    ///
    /// Related messages:
    /// - `SCANNER_TOKENS`
    /// - `SCANNER_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn scanner_new_tokens(
        &self,
        request: &ScannerTokensRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/scanner/tokens/new",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Searches scanner tokens by trimmed text or performs exact token or pair lookups with repeatable `lookup=CHAIN:ADDRESS` values. Authentication is optional. Query and lookup modes are mutually exclusive; lookup accepts up to 50 values and is not paginated, while text search uses cursor pagination.
    ///
    /// # Arguments
    ///
    /// * `query` - Token name, symbol, token address, or pair address to search for. A blank value does not start a text search.
    /// * `chain` - Only return text-search results on this chain. It does not affect `lookup`.
    /// * `time_frame` - Window the returned metrics are measured over. Defaults to `24H`. `lookup` always uses `24H`.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. `lookup` is not paginated.
    /// * `lookup` - Repeat this parameter to look up exact tokens or pairs, as `lookup=CHAIN:ADDRESS`. Up to 50 are allowed, and it cannot be combined with `query`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn scanner_tokens_search(
        &self,
        request: &ScannerTokensSearchQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/scanner/tokens/search",
                None,
                QueryBuilder::new()
                    .structured_query("query", request.query.clone())
                    .serialize("chain", request.chain.clone())
                    .serialize("timeFrame", request.time_frame.clone())
                    .string("cursor", request.cursor.clone())
                    .string_array("lookup", request.lookup.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns tokens ranked by descending price gain over the path `timeframe` (`5M`, `1H`, `6H`, or `24H`). Send the required `ScannerTokensRequest` body to apply optional filters, sorting, view selection, and cursor pagination. Authentication is optional.
    ///
    /// ### Live updates
    ///
    /// Subscribe to the `scanner:tokens` topic with scanner filter and selection parameters for live updates. Receive `SCANNER_TOKENS` snapshot events and `SCANNER_UPDATE` events, with each payload in `data`, until you unsubscribe or the WebSocket closes. Use the subscription ID from the acknowledgement to unsubscribe, and `meta.windowId` to distinguish concurrent subscriptions.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `scanner_tokens` (`scanner:tokens`)
    ///
    /// Related messages:
    /// - `SCANNER_TOKENS`
    /// - `SCANNER_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `timeframe` - Window the price gain is measured over. It overrides `timeFrame` in the body, but `rankBy` and `orderBy` in the body still win.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn scanner_top_gainers_tokens(
        &self,
        timeframe: &TimeFrame,
        request: &ScannerTokensRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/scanner/tokens/top-gainers/{}", timeframe),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns tokens ranked by traded volume for the selected timeframe. The required JSON body may include filters, pagination, and sorting controls; `{}` is valid. Authentication is optional.
    ///
    /// ### Live updates
    ///
    /// Subscribe to the `scanner:tokens` WebSocket topic for live results matching this request. You may provide token filters, cursor parameters, and view settings. Without `endCursor`, the subscription tracks live page one; `startCursor` requires `endCursor` and selects a fixed cursor range. The stream emits `SCANNER_TOKENS` snapshots and `SCANNER_UPDATE` token updates until you unsubscribe or close the WebSocket. Use the subscription acknowledgement's `subId` to unsubscribe and `meta.windowId` to identify concurrent subscriptions.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `scanner_tokens` (`scanner:tokens`)
    ///
    /// Related messages:
    /// - `SCANNER_TOKENS`
    /// - `SCANNER_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `timeframe` - Window the traded volume is measured over.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn scanner_top_volume_tokens(
        &self,
        timeframe: &TimeFrame,
        request: &ScannerTokensRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/scanner/tokens/top-volume/{}", timeframe),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns filtered tokens for the requested activity window, normally ranked to surface high buy pressure and positive price movement. Send a JSON `ScannerTokensRequest` with optional token filters, pagination, view, ranking, and ordering controls. Authentication is optional.
    ///
    /// ### Live updates
    ///
    /// Subscribe to the `scanner:tokens` topic with `ScannerTokensSubscriptionParams` to receive live results. The stream sends `SCANNER_TOKENS` full snapshots followed by `SCANNER_UPDATE` frames containing the current token list, and remains active until unsubscribe or WebSocket close. Use the subscribe acknowledgement's `subId` to unsubscribe. Concurrent subscriptions are distinguished by `meta.windowId` from the subscribe acknowledgement.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `scanner_tokens` (`scanner:tokens`)
    ///
    /// Related messages:
    /// - `SCANNER_TOKENS`
    /// - `SCANNER_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `timeframe` - Window the trending ranking is measured over.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn scanner_trending_tokens(
        &self,
        timeframe: &TimeFrame,
        request: &ScannerTokensRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/scanner/tokens/trending/{}", timeframe),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns scanner tokens matching the request filters for the activity window selected by `timeframe`. Authentication is optional.
    ///
    /// ### Live updates
    ///
    /// Subscribe to the WebSocket topic `scanner:tokens` with scanner subscription parameters for live results. Read `SCANNER_TOKENS` snapshots and `SCANNER_UPDATE` updates from each message's `data` field. The subscription remains active until unsubscribed or the connection closes; use the acknowledgement's `subId` to unsubscribe and `meta.windowId` to distinguish concurrent subscriptions.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `scanner_tokens` (`scanner:tokens`)
    ///
    /// Related messages:
    /// - `SCANNER_TOKENS`
    /// - `SCANNER_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `timeframe` - Window the metrics and ranking are measured over. It overrides `timeFrame` in the body.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn scanner_tokens_by_timeframe(
        &self,
        timeframe: &TimeFrame,
        request: &ScannerTokensRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/scanner/tokens/{}", timeframe),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns a snapshot of recently graduated bonding-curve tokens. Send optional filters and a cursor in a `ScannerTokensRequest`; results are ordered newest first and limited to graduated tokens.
    ///
    /// ### Live updates
    ///
    /// For live updates, subscribe to the `scanner:trenches` WebSocket topic with `phase: "graduated"`, supported cursor bounds, and supported token-filter values. Handle `SCANNER_TOKENS` snapshot events and `SCANNER_UPDATE` token-list updates; read each payload from `data`. The subscription remains active until you unsubscribe or close the connection. Use the `subId` from the subscribe acknowledgment to unsubscribe, and use `meta.windowId` to distinguish concurrent subscriptions.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `scanner_trenches` (`scanner:trenches`)
    ///
    /// Related messages:
    /// - `SCANNER_TOKENS`
    /// - `SCANNER_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn scanner_trenches_graduated(
        &self,
        request: &ScannerTokensRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/scanner/trenches/graduated",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Lists supported-launchpad tokens that remain on a bonding curve and are approaching graduation. This read-only endpoint accepts anonymous or bearer-authenticated requests. Send a JSON `ScannerTokensRequest`; omitted or `null` fields use server defaults. The graduating phase ranks results by migration in descending order and excludes graduated tokens. The response includes matching tokens, scanner statistics, and opaque cursor-pagination fields.
    ///
    /// ### Live updates
    ///
    /// Subscribe to the `scanner:trenches` WebSocket topic with `phase` set to `graduating` and optional flattened token filters. The subscription remains active until unsubscribed or the connection closes. `SCANNER_TOKENS` frames contain snapshots in `data`, while `SCANNER_UPDATE` frames contain item updates in `data`. Use `topic` and `meta.windowId` to associate frames with the subscription, and unsubscribe with the acknowledgement's `subId`.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `scanner_trenches` (`scanner:trenches`)
    ///
    /// Related messages:
    /// - `SCANNER_TOKENS`
    /// - `SCANNER_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn scanner_trenches_graduating(
        &self,
        request: &ScannerTokensRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/scanner/trenches/graduating",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Lists newly created bonding-curve tokens. Send scanner filters and an optional pagination cursor in the request body. This route always orders results by age descending and ignores `tokenFilter.scope.graduation`. If `tokenFilter.scope.platforms` is omitted or `null`, it defaults to `PUMPFUN`, `MOONSHOT`, `RAYDIUM_LAUNCH`, `METEORA_BONDING_CURVE`, `LETS_BONK`, `BELIEVE`, and `BAGS`; an explicitly empty list is preserved.
    ///
    /// ### Live updates
    ///
    /// Live updates are available on the `scanner:trenches` WebSocket topic. Subscribe with `phase: "new"` and the flattened token-filter parameters; the server applies this phase's ordering and graduation behavior. Receive `SCANNER_TOKENS` events containing full snapshots and `SCANNER_UPDATE` events containing updated scanner items. The stream continues until you unsubscribe or close the connection; unsubscribe using the `subId` from the subscription acknowledgement.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `scanner_trenches` (`scanner:trenches`)
    ///
    /// Related messages:
    /// - `SCANNER_TOKENS`
    /// - `SCANNER_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn scanner_trenches_new(
        &self,
        request: &ScannerTokensRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/scanner/trenches/new",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
