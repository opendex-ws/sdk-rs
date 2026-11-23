use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct BotsV2Client {
    pub http_client: HttpClient,
}

impl BotsV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns bots owned by the authenticated user and organization in cursor-paginated order, optionally filtered by `status`, `sourceType`, and `chain`. Use the opaque `nextCursor` to request the next page.
    ///
    /// ### Live updates
    ///
    /// Subscribe to `bots:list` with optional status, source-type, chain, and cursor-window parameters. `BOTS` frames contain the bounded matching window, not the full bot inventory.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_list` (`bots:list`)
    ///
    /// Related messages:
    /// - `BOTS`
    ///
    /// # Arguments
    ///
    /// * `limit` - Maximum bots in the page. Defaults to 20 and is capped at 100.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `source_type` - Only return rows from this source family. Omit it to include every family.
    /// * `chain` - Only return bots on this chain. Omit it to include every chain.
    /// * `status` - Only return active or paused bots. Omit it to include both statuses.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_list(
        &self,
        request: &BotsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BotsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/bots",
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .string("cursor", request.cursor.clone())
                    .serialize("sourceType", request.source_type.clone())
                    .serialize("chain", request.chain.clone())
                    .serialize("status", request.status.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns a cursor-paginated page of confirmed USD balance changes from swaps attributed to the authenticated user’s bots, optionally filtered by source family or chain.
    ///
    /// ### Live updates
    ///
    /// Authenticated WebSocket subscription for the live `bots:balance-changes` topic. Pass optional `chain` (`SOL` or `RH`), `sourceType` (`CALLER`, `TG`, `LIST`, `WALLET`), `startCursor`, `endCursor`, and `limit` parameters. The `limit` defaults to 20, must be positive, and must be from 1 through 100. `startCursor` requires `endCursor` and selects a fixed window; otherwise the subscription remains live. The server sends `BOTS_BALANCE_CHANGES` frames with a `BotBalanceChangesResponse` in `data`. Unsubscribe using the `subId` from the subscription acknowledgment, or the stream ends when the WebSocket connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_balance_changes` (`bots:balance-changes`)
    ///
    /// Related messages:
    /// - `BOTS_BALANCE_CHANGES`
    ///
    /// # Arguments
    ///
    /// * `limit` - Maximum balance changes in the page. Defaults to 20 and is capped at 100.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `source_type` - Only return rows from this source family. Omit it to include every family.
    /// * `chain` - Only return changes on this chain. Omit it to include every chain.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_get_global_balance_changes(
        &self,
        request: &BotsGetGlobalBalanceChangesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BotBalanceChangesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/bots/balance-changes",
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .string("cursor", request.cursor.clone())
                    .serialize("sourceType", request.source_type.clone())
                    .serialize("chain", request.chain.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Creates or updates the authenticated user's bot identified by the submitted source. Use source types CALLER, TG, LIST, or WALLET and `chainConfigs` keyed by SOL and RH. Returns the resulting bot. Bearer authentication is required.
    ///
    /// ### Live updates
    ///
    /// Supports authenticated live WebSocket subscriptions using optional request-derived topic parameters where applicable. Subscribe to bots:list, bots:stats, or bots:logs to receive BOTS bot-list, BOTS_STATS aggregate-statistics, or BOTS_LOGS bot-log full-state frames. Each frame includes topic, event, data, and live-window metadata; messages continue until unsubscribe or connection close, and the subscription acknowledgement's `subId` is used to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_list` (`bots:list`)
    /// - `bots_stats` (`bots:stats`)
    /// - `bots_logs` (`bots:logs`)
    ///
    /// Related messages:
    /// - `BOTS`
    /// - `BOTS_STATS`
    /// - `BOTS_LOGS`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_create(
        &self,
        request: &CreateBotRequest,
        options: Option<RequestOptions>,
    ) -> Result<Bot, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/bots/create",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns log entries for the authenticated user's bots, optionally filtered by source family, chain, category, or outcome. Results use cursor pagination.
    ///
    /// ### Live updates
    ///
    /// Authenticated live stream for bot logs on the bots:logs topic. BOTS_LOGS events contain BotLogsResponse data and live-window metadata; unsubscribe with the subscription ID from the acknowledgement.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_logs` (`bots:logs`)
    ///
    /// Related messages:
    /// - `BOTS_LOGS`
    ///
    /// # Arguments
    ///
    /// * `limit` - Maximum log entries in the page. Defaults to 20.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `source_type` - Only return rows from this source family. Omit it to include every family.
    /// * `chain` - Only return logs for this chain. Omit it to include every chain.
    /// * `category` - Only return logs in this category. Omit it to include every category.
    /// * `status` - Only return logs with this outcome. Omit it to include both.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_get_global_logs(
        &self,
        request: &BotsGetGlobalLogsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BotLogsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/bots/logs",
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .string("cursor", request.cursor.clone())
                    .serialize("sourceType", request.source_type.clone())
                    .serialize("chain", request.chain.clone())
                    .serialize("category", request.category.clone())
                    .serialize("status", request.status.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns aggregate bot trading statistics for the authenticated user's organization and accessible wallet scope, optionally filtered by source family and chain.
    ///
    /// ### Live updates
    ///
    /// Authenticated live updates are available on the `bots:stats` WebSocket topic. Subscribe with optional `sourceType` and `chain` filters; matching `BOTS_STATS` frames contain the aggregate `BotStats` value in `data` and continue until unsubscribed or the connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_stats` (`bots:stats`)
    ///
    /// Related messages:
    /// - `BOTS_STATS`
    ///
    /// # Arguments
    ///
    /// * `source_type` - Only return rows from this source family. Omit it to include every family.
    /// * `chain` - Only count bots on this chain. Omit it to include every chain.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_get_stats(
        &self,
        request: &BotsGetStatsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BotStats, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/bots/stats",
                None,
                QueryBuilder::new()
                    .serialize("sourceType", request.source_type.clone())
                    .serialize("chain", request.chain.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Requires bearer authentication. Returns a cursor-paginated snapshot of currently active bot trades. Filter results by source family or chain, and use the returned cursor to request another page.
    ///
    /// ### Live updates
    ///
    /// Authenticated live subscriptions provide updates related to this HTTP snapshot. Subscribe to `bots:trades:active` for bot active-trade updates, `trades:active` for the authenticated user's active-trade list, or `user:{userId}` for user trade updates. The subscriptions emit `BOTS_TRADES`, `USER_TRADES_UPDATE`, or `USER_TRADE_UPDATE` events. Streams continue until you unsubscribe or close the connection; use the subscription acknowledgement's `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_trades_active` (`bots:trades:active`)
    /// - `trades_active` (`trades:active`)
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `BOTS_TRADES`
    /// - `USER_TRADES_UPDATE`
    /// - `USER_TRADE_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `limit` - Maximum trades in the page. Defaults to 20.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `source_type` - Only return rows from this source family. Omit it to include every family.
    /// * `chain` - Only return trades on this chain. Omit it to include every chain.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_get_global_active_trades(
        &self,
        request: &BotsGetGlobalActiveTradesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ActiveTradesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/bots/trades/active",
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .string("cursor", request.cursor.clone())
                    .serialize("sourceType", request.source_type.clone())
                    .serialize("chain", request.chain.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Lists completed bot trades for the authenticated user. Optionally filter by source type or chain; results use cursor pagination.
    ///
    /// ### Live updates
    ///
    /// Authenticated WebSocket clients can subscribe to `bots:trades:completed` with optional `BotsListPageSource` parameters for `BOTS_TRADES`, or to `trades:completed` with optional `LivecursorWindowParams` for `USER_TRADES_UPDATE`; the latter resolves to the authenticated user's topic. After authentication succeeds, the `user:{userId}` topic is subscribed automatically for `USER_TRADE_UPDATE`. Each subscription remains active until unsubscribed or the WebSocket connection closes. Use the `subId` from the `subscribed` acknowledgement in an `unsubscribe` message.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_trades_completed` (`bots:trades:completed`)
    /// - `trades_completed` (`trades:completed`)
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `BOTS_TRADES`
    /// - `USER_TRADES_UPDATE`
    /// - `USER_TRADE_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `limit` - Maximum trades in the page. Defaults to 20.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `source_type` - Only return rows from this source family. Omit it to include every family.
    /// * `chain` - Only return trades on this chain. Omit it to include every chain.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_get_global_completed_trades(
        &self,
        request: &BotsGetGlobalCompletedTradesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CompletedTradesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/bots/trades/completed",
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .string("cursor", request.cursor.clone())
                    .serialize("sourceType", request.source_type.clone())
                    .serialize("chain", request.chain.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns an accessible bot identified by its UUID, including its status, source, per-chain configurations, statistics, and creation timestamp. Requires bearer authentication.
    ///
    /// ### Live updates
    ///
    /// Related live updates are available through the authenticated `bots:list` WebSocket topic. The stream emits `BOTS` messages containing the current bot-list state until you unsubscribe or the WebSocket connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_list` (`bots:list`)
    ///
    /// Related messages:
    /// - `BOTS`
    ///
    /// # Arguments
    ///
    /// * `id` - Identifier of the bot.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_get(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Bot, ApiError> {
        self.http_client
            .execute_request(Method::GET, &format!("v2/bots/{}", id), None, None, options)
            .await
    }

    /// Deletes the bot identified by the UUID in `id`. Requires bearer authentication and returns the deleted bot's UUID in the response `id` field.
    ///
    /// ### Live updates
    ///
    /// Authenticated clients can subscribe to `bots:list`, `bots:stats`, or `bots:logs` to receive `BOTS`, `BOTS_STATS`, or `BOTS_LOGS` frames. Subscriptions remain active until the client unsubscribes or the WebSocket connection closes; use the acknowledgement's `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_list` (`bots:list`)
    /// - `bots_stats` (`bots:stats`)
    /// - `bots_logs` (`bots:logs`)
    ///
    /// Related messages:
    /// - `BOTS`
    /// - `BOTS_STATS`
    /// - `BOTS_LOGS`
    ///
    /// # Arguments
    ///
    /// * `id` - Identifier of the bot to delete.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_delete(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeleteBotResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/bots/{}", id),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns the authenticated user's cursor-paginated USD balance changes for an accessible bot, ordered newest first, with swap ID descending as the tie-breaker.
    ///
    /// ### Live updates
    ///
    /// Authenticated live stream for one bot's balance changes. Subscribe to `bots:{botId}:balance-changes` with the required UUID `botId`; the topic is `bots:{botId}:balance-changes`. Broadcasts use the `BOTS_BALANCE_CHANGES` event and contain the current response in `data`. The stream continues until unsubscribed with the acknowledgement's `subId` or until the WebSocket closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bot_balance_changes` (`bots:{botId}:balance-changes`)
    ///
    /// Related messages:
    /// - `BOTS_BALANCE_CHANGES`
    ///
    /// # Arguments
    ///
    /// * `id` - Identifier of the bot.
    /// * `limit` - Maximum balance changes in the page. Defaults to 20 and is capped at 100.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_get_balance_changes(
        &self,
        id: &str,
        request: &BotsGetBalanceChangesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BotBalanceChangesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/bots/{}/balance-changes", id),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the bot’s activity logs in reverse chronological order as a cursor-paginated list. If limit is omitted, 20 entries are returned; values must be from 1 through 100. Bearer-token authentication is required.
    ///
    /// ### Live updates
    ///
    /// The HTTP response is a snapshot; authenticated live updates for this bot are available on the bots_logs v2 WebSocket topic. Subscribe with the bot’s log window parameters to receive BOTS_LOGS events whose data is a BotLogsResponse. Updates continue until you unsubscribe or close the connection. Use the subscription acknowledgement `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_logs` (`bots:logs`)
    ///
    /// Related messages:
    /// - `BOTS_LOGS`
    ///
    /// # Arguments
    ///
    /// * `id` - Identifier of the bot.
    /// * `limit` - Maximum log entries in the page. Defaults to 20 and is capped at 100.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_get_logs(
        &self,
        id: &str,
        request: &BotsGetLogsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BotLogsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/bots/{}/logs", id),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Requires bearer authentication. Sets the specified bot's status to `ACTIVE` or `PAUSED` and returns the updated bot.
    ///
    /// ### Live updates
    ///
    /// Related authenticated live subscriptions cover `bots:list`, `bots:stats`, and `bots:logs`. Status changes can be observed as `BOTS`, `BOTS_STATS`, and `BOTS_LOGS` events, respectively. Subscriptions remain active until you unsubscribe or close the connection; unsubscribe with the acknowledgement's `subId`.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_list` (`bots:list`)
    /// - `bots_stats` (`bots:stats`)
    /// - `bots_logs` (`bots:logs`)
    ///
    /// Related messages:
    /// - `BOTS`
    /// - `BOTS_STATS`
    /// - `BOTS_LOGS`
    ///
    /// # Arguments
    ///
    /// * `id` - Identifier of the bot to enable or disable.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_status(
        &self,
        id: &str,
        request: &UpdateBotStatusRequest,
        options: Option<RequestOptions>,
    ) -> Result<Bot, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/bots/{}/status", id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns the currently active trades for the specified bot. Requires a bearer token and supports filtering by token and chain. The response includes a `trades` array and, when more results are available, a next cursor.
    ///
    /// ### Live updates
    ///
    /// Authenticated WebSocket subscriptions related to this operation provide live active-trade state and updates through `BOTS_TRADES`, `USER_TRADES_UPDATE`, and `USER_TRADE_UPDATE` events. Available scopes are `bots:trades:active`, `bots:{botId}:trades:active` with a bot UUID, the authenticated user's `trades:active` scope, and the authenticated `user:{userId}` topic. The bot-specific scope accepts live cursor window parameters. Streams remain active until you unsubscribe or close the connection; use the subscription acknowledgement's `subId` to unsubscribe. Treat messages as live list changes: they can refresh trades or identify removed trade IDs rather than preserving the original HTTP response.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_trades_active` (`bots:trades:active`)
    /// - `bot_trades_active` (`bots:{botId}:trades:active`)
    /// - `trades_active` (`trades:active`)
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `BOTS_TRADES`
    /// - `USER_TRADES_UPDATE`
    /// - `USER_TRADE_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `id` - Identifier of the bot.
    /// * `limit` - Maximum trades in the page. Defaults to 20 and is capped at 100.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `token` - Only return trades on this token. Omit it to include every token.
    /// * `chain` - Only return trades on this chain. Omit it to include every chain.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_get_active_trades(
        &self,
        id: &str,
        request: &BotsGetActiveTradesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ActiveTradesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/bots/{}/trades/active", id),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .string("cursor", request.cursor.clone())
                    .serialize("token", request.token.clone())
                    .serialize("chain", request.chain.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns completed trades for a bot accessible to the authenticated caller. Use `limit` and the opaque `cursor` for pagination, and optionally filter results by token address and chain.
    ///
    /// ### Live updates
    ///
    /// After authenticating, clients can subscribe to completed-trade updates for the caller's bots or for a specific accessible bot. The topics `bots:trades:completed` and `bots:{botId}:trades:completed` emit `BOTS_TRADES` full-state frames; `trades:completed:{userId}` emits `USER_TRADES_UPDATE` frames; and the automatically subscribed `user:{userId}` topic emits `USER_TRADE_UPDATE` frames and may carry other user events. Subscriptions remain active until unsubscribed or the connection closes; unsubscribe with the ID from the subscription acknowledgement.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_trades_completed` (`bots:trades:completed`)
    /// - `bot_trades_completed` (`bots:{botId}:trades:completed`)
    /// - `trades_completed` (`trades:completed`)
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `BOTS_TRADES`
    /// - `USER_TRADES_UPDATE`
    /// - `USER_TRADE_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `id` - Identifier of the bot.
    /// * `limit` - Maximum trades in the page. Defaults to 20 and is capped at 100.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `token` - Only return trades on this token. Omit it to include every token.
    /// * `chain` - Only return trades on this chain. Omit it to include every chain.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_get_completed_trades(
        &self,
        id: &str,
        request: &BotsGetCompletedTradesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CompletedTradesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/bots/{}/trades/completed", id),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .string("cursor", request.cursor.clone())
                    .serialize("token", request.token.clone())
                    .serialize("chain", request.chain.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Applies chain-specific configuration patches to an autobuy or copytrade bot identified by `id` and returns the updated bot. Authentication is required.
    ///
    /// ### Live updates
    ///
    /// A successful update can asynchronously publish changes to authenticated subscribers of `bots:list`, `bots:stats`, and `bots:logs` as `BOTS`, `BOTS_STATS`, and `BOTS_LOGS` events. Messages continue until the subscriber unsubscribes or the WebSocket closes. Publication errors do not affect the completed HTTP response.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_list` (`bots:list`)
    /// - `bots_stats` (`bots:stats`)
    /// - `bots_logs` (`bots:logs`)
    ///
    /// Related messages:
    /// - `BOTS`
    /// - `BOTS_STATS`
    /// - `BOTS_LOGS`
    ///
    /// # Arguments
    ///
    /// * `id` - Identifier of the bot to update.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn bots_update(
        &self,
        id: &str,
        request: &UpdateBotRequest,
        options: Option<RequestOptions>,
    ) -> Result<Bot, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/bots/{}/update", id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
