use crate::api::*;
use crate::{ApiError, ByteStream, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct TokenV2Client {
    pub http_client: HttpClient,
}

impl TokenV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Fetch the image for a token or pair address through the image proxy. Pair addresses are resolved to their associated token before image lookup.
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `address` - Token or pair address. A pair address resolves to its token.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Streaming file download (use .into_bytes() to collect or stream chunks)
    pub async fn token_image(
        &self,
        chain: &Chain,
        address: &Address,
        options: Option<RequestOptions>,
    ) -> Result<ByteStream, ApiError> {
        self.http_client
            .execute_stream_request(
                Method::GET,
                &format!("v2/token/image/{}/{}", chain, address.0),
                None,
                None,
                options,
            )
            .await
    }

    /// Batch-resolves token or pair addresses across SOL and RH. Submit zero or more repeated `lookup=CHAIN:ADDRESS` query values; authentication is optional.
    ///
    /// ### Live updates
    ///
    /// This endpoint has no batch WebSocket topic. Subscribe separately for each resolved token using `token:{chain}:{address}:price`, `token:{chain}:{address}:stats`, `token:{chain}:{address}:holders`, or `token:{chain}:{address}:migration`; subscriptions remain active until you unsubscribe or the connection closes. Use the `subId` from the subscription acknowledgement to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `token_price` (`token:{chain}:{address}:price`)
    /// - `token_stats` (`token:{chain}:{address}:stats`)
    /// - `token_holders` (`token:{chain}:{address}:holders`)
    /// - `token_migration` (`token:{chain}:{address}:migration`)
    ///
    /// Related messages:
    /// - `TOKEN_PRICE`
    /// - `TOKEN_STATS`
    /// - `TOKEN_HOLDER_COUNT`
    /// - `TOKEN_MIGRATION`
    ///
    /// # Arguments
    ///
    /// * `lookup` - Repeat this parameter to look up exact tokens or pairs, as `lookup=CHAIN:ADDRESS`. Up to 20 are allowed. Lookups that resolve to nothing are left out.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn token_multi(
        &self,
        request: &TokenMultiQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TokenMultiResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/token/multi",
                None,
                QueryBuilder::new()
                    .serialize_array("lookup", request.lookup.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the latest available USD prices for supported native tokens. The `prices` object is keyed by `SOL` and `RH`; chains without an available price are omitted.
    ///
    /// ### Live updates
    ///
    /// To receive live native-token price updates, subscribe to the v2 WebSocket topic `peg-prices`. Each update is a `PEG_PRICES` broadcast with `{ "topic": "peg-prices", "event": "PEG_PRICES", "data": <NativePricesResponse> }`; `data` has the same shape as the REST response. Updates continue until you unsubscribe or close the connection; use the subscription acknowledgement's `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `peg_prices` (`peg-prices`)
    ///
    /// Related messages:
    /// - `PEG_PRICES`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn token_native_prices(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<NativePricesResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/token/native-prices", None, None, options)
            .await
    }

    /// Returns an overview of the specified token or trading pair on the selected chain. A token address resolves to its primary pair; a pair address preserves pair-scoped data and follows migration to the live pool. Related WebSocket topics provide supported price, statistics, holder-count, and migration updates.
    ///
    /// ### Live updates
    ///
    /// After subscription, the server streams supported updates until you unsubscribe or close the WebSocket. `token:{chain}:{address}:price` emits `TOKEN_PRICE` updates for price, market cap, and liquidity; `...:stats` emits `TOKEN_STATS`; `...:holders` emits `TOKEN_HOLDER_COUNT`; and `...:migration` emits `TOKEN_MIGRATION`. ATH, favourite status, socials, taxes, and safety-like fields are not live on these topics.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `token_price` (`token:{chain}:{address}:price`)
    /// - `token_stats` (`token:{chain}:{address}:stats`)
    /// - `token_holders` (`token:{chain}:{address}:holders`)
    /// - `token_migration` (`token:{chain}:{address}:migration`)
    ///
    /// Related messages:
    /// - `TOKEN_PRICE`
    /// - `TOKEN_STATS`
    /// - `TOKEN_HOLDER_COUNT`
    /// - `TOKEN_MIGRATION`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `address` - Token or pair address. A token address resolves to its best pair; a pair address stays pinned to that pair through migration.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn token_overview(
        &self,
        chain: &Chain,
        address: &str,
        options: Option<RequestOptions>,
    ) -> Result<TokenSnapshot, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}", chain, address),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns a point-in-time snapshot of all-time-high market data for the resolved token or pair over the requested time window. Pass `since` as a Unix epoch timestamp in seconds; response timestamps use Unix epoch milliseconds and include ISO 8601 string companions such as `2026-07-27T18:42:15.123Z`.
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `address` - Token or pair address. A token address resolves to its best pair; a pair address stays pinned to that pair through migration.
    /// * `since` - Start of the window, as Unix epoch seconds. Defaults to the creation time of the resolved token or pair.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn token_ath(
        &self,
        chain: &Chain,
        address: &str,
        request: &TokenAthQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TokenAthResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/ath", chain, address),
                None,
                QueryBuilder::new()
                    .int("since", request.since.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns up to 20 caller-activity records for the specified token or pair, in newest-first order. Unauthenticated responses include built-in callers only; authenticated responses may also include callers from the user's lists, Telegram connections, and copytrade wallets.
    ///
    /// ### Live updates
    ///
    /// Streams `TOKEN_FEED_CALL` frames on `token:{chain}:{address}:feed`. Each frame contains `topic`, `event`, `data`, and `meta`, with `data` as a `WatchlistCallItem`. Subscribe with the same `chain` and `address` as the REST request and unsubscribe using the subscription acknowledgment's `subId`; the stream remains active until unsubscribed or the WebSocket closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `token_feed` (`token:{chain}:{address}:feed`)
    ///
    /// Related messages:
    /// - `TOKEN_FEED_CALL`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `address` - Token or pair address. A token address resolves to its best pair; a pair address stays pinned to that pair through migration.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 20 calls.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn token_calls(
        &self,
        chain: &Chain,
        address: &str,
        request: &TokenCallsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TokenCallsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/calls", chain, address),
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns OHLCV candles for a token or pair. The `timeframe` selects aggregation, and `mode` selects price or market-cap values. A token address resolves to the token’s primary pair; a pair address follows migration to the live pool with pre-migration history included.
    ///
    /// ### Live updates
    ///
    /// Subscribe to `token:{chain}:{address}:candle:{timeframe}:price` for default price updates, or to `token:{chain}:{address}:candle:{timeframe}:{mode}` for `price` or `marketCap` updates. Each update is a `TOKEN_CANDLE` message containing candle data under `data`; the stream ends when unsubscribed or when the WebSocket closes. These topics are separate from the token catch-all subscription.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `token_candle_default` (`token:{chain}:{address}:candle:{timeframe}`)
    /// - `token_candle` (`token:{chain}:{address}:candle:{timeframe}:{mode}`)
    ///
    /// Related messages:
    /// - `TOKEN_CANDLE`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `address` - Token or pair address. A pair address pins the candles to that pair and follows it after migration, stitching in the pre-migration history.
    /// * `timeframe` - Interval each candle covers.
    /// * `mode` - Whether the candle values are token price or market cap. Defaults to `price`.
    /// * `from` - Inclusive start of the window, as Unix epoch seconds.
    /// * `to` - Inclusive end of the window, as Unix epoch seconds. Defaults to now.
    /// * `count` - Maximum candles to return. Defaults to 300 and is capped at 5000. It cannot be combined with both `from` and `to`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn token_candles(
        &self,
        chain: &Chain,
        address: &str,
        request: &TokenCandlesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CandlesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/candles", chain, address),
                None,
                QueryBuilder::new()
                    .serialize("timeframe", Some(request.timeframe.clone()))
                    .serialize("mode", request.mode.clone())
                    .int("from", request.from.clone())
                    .int("to", request.to.clone())
                    .int("count", request.count.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the points worth marking on a token's price chart, meaning swaps by tracked wallets and by the caller, calls on the token, and its migration off the bonding curve. Bound the window with `from` and `to` to match the visible chart range.
    ///
    /// ### Live updates
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `token_chart_markers` (`token:{chain}:{address}:chart_markers`)
    ///
    /// Related messages:
    /// - `CHART_MARKERS`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `address` - Token or pair address.
    /// * `from` - Window start, Unix epoch seconds. Defaults to 12 hours before `to`.
    /// * `to` - End of the window, as Unix epoch seconds. Omit it for no upper bound.
    /// * `min_usd` - Inclusive floor on marker size in USD. Defaults to 10.
    /// * `max_usd` - Inclusive ceiling on marker size in USD. Must not be below `minUsd`.
    /// * `curated` - Show only markers from wallets you track. Requires authentication.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn token_chart_markers(
        &self,
        chain: &Chain,
        address: &str,
        request: &TokenChartMarkersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TokenChartMarkersResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/chart-markers", chain, address),
                None,
                QueryBuilder::new()
                    .int("from", request.from.clone())
                    .int("to", request.to.clone())
                    .float("minUsd", request.min_usd.clone())
                    .float("maxUsd", request.max_usd.clone())
                    .bool("curated", request.curated.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns a cursor-paginated page of eligible same-chain tokens created by the developer associated with the supplied token or pair address. The response includes the developer address, token records, aggregate statistics, and pagination cursors, or JSON `null` when no usable developer history is available.
    ///
    /// ### Live updates
    ///
    /// Subscribe to token:{chain}:{address}:dev_tokens to receive TOKEN_DEV_TOKENS full-state frames. Each frame contains topic, event, data, and meta; data is the current developer-token page or JSON `null`. Subscription windows support `endCursor` and `startCursor`, and frames continue until unsubscribe or WebSocket close; use the subscription acknowledgement's `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `token_dev_tokens` (`token:{chain}:{address}:dev_tokens`)
    ///
    /// Related messages:
    /// - `TOKEN_DEV_TOKENS`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `address` - Token or pair address. A pair address resolves to its token before the developer wallet is looked up.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn token_dev_tokens(
        &self,
        chain: &Chain,
        address: &str,
        request: &TokenDevTokensQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Option<Option_>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/dev-tokens", chain, address),
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns token holder records, holder counts, distribution data, and cursor-pagination fields.
    ///
    /// ### Live updates
    ///
    /// Subscribe to `token:{chain}:{address}:holders` for live holder updates. Messages may be `TOKEN_HOLDER_COUNT`, `TOKEN_HOLDER_BALANCES`, `TOKEN_HOLDERS_CHANGE`, or `TOKEN_HOLDERS`; unsubscribe with the subscription acknowledgement's `subId`, or close the WebSocket.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `token_holders` (`token:{chain}:{address}:holders`)
    ///
    /// Related messages:
    /// - `TOKEN_HOLDER_COUNT`
    /// - `TOKEN_HOLDER_BALANCES`
    /// - `TOKEN_HOLDERS_CHANGE`
    /// - `TOKEN_HOLDERS`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `address` - Token or pair address. A token address resolves to its best pair; a pair address stays pinned to that pair through migration.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 50 holders.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn token_holders(
        &self,
        chain: &Chain,
        address: &str,
        request: &TokenHoldersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TokenHoldersResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/holders", chain, address),
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the non-paginated liquidity-pair market data for the token identified by `address` on `chain`. A token address resolves through its primary pair; a pair address follows migration to the live pool and returns the associated token's pools.
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `address` - Token or pair address. A pair address follows migration to the live pool and returns the pools for that pair's token.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn token_pairs(
        &self,
        chain: &Chain,
        address: &str,
        options: Option<RequestOptions>,
    ) -> Result<TokenPairsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/pairs", chain, address),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns the current contract-security audit and holder statistics for the specified token or liquidity-pair address on the selected chain.
    ///
    /// ### Live updates
    ///
    /// Subscribe to `token:{chain}:{address}:safety` with the request's `chain` and `address` to receive `TOKEN_SAFETY` broadcasts. Each broadcast contains the current safety response in `data`; the subscription continues until unsubscribed or the WebSocket closes. Use the subscription acknowledgement's `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `token_safety` (`token:{chain}:{address}:safety`)
    ///
    /// Related messages:
    /// - `TOKEN_SAFETY`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `address` - Token or pair address. A token address resolves to its best pair; a pair address stays pinned to that pair through migration.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn token_safety(
        &self,
        chain: &Chain,
        address: &str,
        options: Option<RequestOptions>,
    ) -> Result<TokenSafetyResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/safety", chain, address),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns recent swaps for the requested token or pair on the specified chain. Results are cursor-paginated in the `swaps` array.
    ///
    /// ### Live updates
    ///
    /// Subscribe to `token:{chain}:{address}:swaps` for live swap events. A token address follows its canonical pair; a pair address pins delivery to that pair and follows migration. Each broadcast has event `TOKEN_SWAPS`, the topic in `topic`, one `TokenSwap` in `data`, and chain and address metadata in `meta`. Optional filters are `side` (`BUY` or `SELL`), inclusive USD bounds (`minUsd` and `maxUsd`), `walletAddress`, and `includeOutlier`; supplied filters are combined. Filtered subscriptions exclude outliers unless `includeOutlier=true`, while subscriptions without parameters are unfiltered. The subscription remains active until unsubscribed or the connection closes; use the acknowledgment's `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `token_swaps` (`token:{chain}:{address}:swaps`)
    ///
    /// Related messages:
    /// - `TOKEN_SWAPS`
    ///
    /// # Arguments
    ///
    /// * `address` - Token or pair address. A token address resolves to its best pair; a pair address stays pinned to that pair through migration.
    /// * `limit` - Maximum swaps in the page. Defaults to 50 and is capped at 100.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `side` - Only return swaps in this direction. Omit it to include both.
    /// * `min_usd` - Inclusive minimum swap value in USD. Omit it for no minimum.
    /// * `max_usd` - Inclusive maximum swap value in USD. Omit it for no maximum.
    /// * `wallet_address` - Only return swaps made by this wallet. Omit it to include every wallet.
    /// * `include_outlier` - Whether to include swaps flagged as outliers. Defaults to `false`.
    /// * `from` - Chain the token is on.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn token_swaps(
        &self,
        chain: &Chain,
        address: &str,
        request: &TokenSwapsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TokenSwapsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/swaps", chain, address),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .string("cursor", request.cursor.clone())
                    .serialize("side", request.side.clone())
                    .float("minUsd", request.min_usd.clone())
                    .float("maxUsd", request.max_usd.clone())
                    .serialize("walletAddress", request.wallet_address.clone())
                    .bool("includeOutlier", request.include_outlier.clone())
                    .int("from", request.from.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns a ranked 90-day snapshot of up to 120 top traders for the requested token or trading pair. A pair address keeps results scoped to that pair, including after migration to its live pool; a token address resolves to its best pair. The response contains a complete `traders` array.
    ///
    /// ### Live updates
    ///
    /// Subscribe to `token:{chain}:{address}:top_traders` for live full top-trader snapshots. The initial snapshot is sent after subscription acknowledgement. Each broadcast uses event `TOKEN_TOP_TRADERS` and includes `topic`, `event`, `data`, and `meta`; subsequent events replace the complete snapshot and may reorder, remove, or add traders. The topic accepts no query or pagination parameters. Streaming continues until you unsubscribe or the WebSocket closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `token_top_traders` (`token:{chain}:{address}:top_traders`)
    ///
    /// Related messages:
    /// - `TOKEN_TOP_TRADERS`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `address` - Token or pair address. A token address resolves to its best pair; a pair address stays pinned to that pair through migration.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn token_top_traders(
        &self,
        chain: &Chain,
        address: &str,
        options: Option<RequestOptions>,
    ) -> Result<TokenTopTradersResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/top-traders", chain, address),
                None,
                None,
                options,
            )
            .await
    }

    /// One wallet's top-trader statistics for the token: rank, amounts traded, remaining balance, PnL, and how long it has held.
    ///
    /// ### Live updates
    ///
    /// Subscribe to `token:{chain}:{address}:top_traders` to receive `TOKEN_TOP_TRADERS` snapshot messages under `data`. The stream is scoped to the token or pair identified by `chain` and `address`; `{wallet}` does not filter it. It remains active until you unsubscribe or the WebSocket connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `token_top_traders` (`token:{chain}:{address}:top_traders`)
    ///
    /// Related messages:
    /// - `TOKEN_TOP_TRADERS`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `address` - Token or pair address. A token address resolves to its best pair; a pair address stays pinned to that pair through migration.
    /// * `wallet` - Address of the trader wallet to report on.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn token_top_trader_detail(
        &self,
        chain: &Chain,
        address: &str,
        wallet: &Address,
        options: Option<RequestOptions>,
    ) -> Result<TokenTopTrader, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/top-traders/{}", chain, address, wallet.0),
                None,
                None,
                options,
            )
            .await
    }
}
