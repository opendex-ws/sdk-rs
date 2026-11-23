use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct TradeV2Client {
    pub http_client: HttpClient,
}

impl TradeV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns the authenticated user's active trades in cursor-paginated pages. Pass the opaque `nextCursor` value from a response as `cursor` to retrieve the next page. When provided, `chain` scopes both returned trades and totals.
    ///
    /// ### Live updates
    ///
    /// Authenticated WebSocket stream for live updates to the active-trades list. Subscribe to `trades:active:{userId}` for an initial `USER_TRADES` snapshot followed by `USER_TRADES_UPDATE` messages; the authenticated `user:{userId}` topic can also send `USER_TRADE_UPDATE` messages. The subscription remains active until you unsubscribe or the connection closes. Unsubscribe with the subscription ID returned in the subscribe acknowledgment.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trades_active` (`trades:active`)
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `USER_TRADES`
    /// - `USER_TRADES_UPDATE`
    /// - `USER_TRADE_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `chain` - Restrict trades and totals to one chain.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_list_active(
        &self,
        request: &TradeListActiveQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ActiveTradesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/trade/active",
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .serialize("chain", request.chain.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the authenticated user’s completed trades in cursor-paginated pages of up to 20 trades. When provided, `chain` scopes both returned trades and totals.
    ///
    /// ### Live updates
    ///
    /// After WebSocket authentication, subscribe to `trades:completed` without window parameters, with only `endCursor`, or with both `startCursor` and `endCursor`; `startCursor` without `endCursor` is rejected. The subscription emits `USER_TRADES` snapshots and `USER_TRADES_UPDATE` list updates. Authentication also subscribes the connection to `user:{userId}` for `USER_TRADE_UPDATE` events. Both update event types can carry multiple trade lifecycle variants. Reconcile affected and removed trade IDs rather than treating updates as complete lists, and unsubscribe using the acknowledgement's `subId` or by closing the connection.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trades_completed` (`trades:completed`)
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `USER_TRADES`
    /// - `USER_TRADES_UPDATE`
    /// - `USER_TRADE_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `chain` - Restrict trades and totals to one chain.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_list_completed(
        &self,
        request: &TradeListCompletedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CompletedTradesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/trade/completed",
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .serialize("chain", request.chain.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the authenticated user's trading presets for slots S1, S2, and S3.
    ///
    /// ### Live updates
    ///
    /// For the authenticated `trade:presets` subscription, send a `subscribe` command for the wire topic `trade:presets`. The server acknowledges the subscription with a `subId`, then sends `TRADE_PRESETS` frames on `user:{userId}`; each frame's `data` contains the full `TradePresetsResponse` for slots S1, S2, and S3. Preset changes publish refreshed data. Use the acknowledgement's `subId` to unsubscribe, or close the connection, to stop the stream.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trade_presets` (`trade:presets`)
    ///
    /// Related messages:
    /// - `TRADE_PRESETS`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_get_presets(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<TradePresetsResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/trade/presets", None, None, options)
            .await
    }

    /// Replaces the authenticated user's trading preset in slot `S1`, `S2`, or `S3` and returns the updated preset.
    ///
    /// ### Live updates
    ///
    /// After authenticating and subscribing to `trade:presets`, receive preset changes as `TRADE_PRESETS` events on `user:{userId}`. Each broadcast contains `topic`, `event`, `data`, and `meta`; `event` is `TRADE_PRESETS` and `data` is a `TradePresetsResponse`. The stream ends when unsubscribed or disconnected.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trade_presets` (`trade:presets`)
    ///
    /// Related messages:
    /// - `TRADE_PRESETS`
    ///
    /// # Arguments
    ///
    /// * `slot` - Preset slot to replace.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_update_preset(
        &self,
        slot: &TradePresetSlot,
        request: &TradePreset,
        options: Option<RequestOptions>,
    ) -> Result<TradePreset, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/trade/presets/{}/update", slot),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns a one-time, gas-only estimate of the network priority fee for a swap on the selected chain. The response includes the fee in native or quote-token units and its USD equivalent.
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain to estimate the fee on.
    /// * `type_` - Fee tier to price the estimate at.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_get_fee_estimate(
        &self,
        chain: &Chain,
        request: &TradeGetFeeEstimateQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TradeFeeEstimateResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/trade/{}/fee-estimate", chain),
                None,
                QueryBuilder::new()
                    .serialize("type", Some(request.r#type.clone()))
                    .build(),
                options,
            )
            .await
    }

    /// Returns the authenticated user's active trade for the specified token. The trade status is `PENDING` or `ACTIVE`, and its execution state may change asynchronously after trade actions. Bearer authentication is required.
    ///
    /// ### Live updates
    ///
    /// Related authenticated WebSocket subscriptions cover `user:{userId}`, `trades:active`, and `trades:completed`. Authentication automatically subscribes to the user topic; subscribe to either trade-list topic as needed, optionally providing live-cursor window parameters. Relevant messages are `USER_TRADE_UPDATE`, `USER_TRADE_UPDATE_ERROR`, `USER_TRADES`, and `USER_TRADES_UPDATE`; process them as asynchronous trade snapshots, lifecycle changes, or update errors. Subscriptions remain active until unsubscribed or the connection closes. Unsubscribe with the `subId` returned in the `subscribed` acknowledgment.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    /// - `trades_active` (`trades:active`)
    /// - `trades_completed` (`trades:completed`)
    ///
    /// Related messages:
    /// - `USER_TRADE_UPDATE`
    /// - `USER_TRADE_UPDATE_ERROR`
    /// - `USER_TRADES`
    /// - `USER_TRADES_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `token` - Address of the token to trade.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_get_token_active(
        &self,
        chain: &Chain,
        token: &Address,
        options: Option<RequestOptions>,
    ) -> Result<ActiveTrade, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/trade/{}/{}/active", chain, token.0),
                None,
                None,
                options,
            )
            .await
    }

    /// Requires bearer authentication. Creates a buy for the token in the path using either an inline buy intent or a preset for slot `S1`, `S2`, or `S3`. A successful response confirms acceptance, not on-chain completion.
    ///
    /// ### Live updates
    ///
    /// Authenticated live updates remain available until you unsubscribe or the WebSocket closes. The `user:{userId}` topic is automatically subscribed after authentication and emits `USER_TRADE_UPDATE` and `USER_TRADE_UPDATE_ERROR`; `trades:active` and `trades:completed` emit live `USER_TRADES` snapshots and accept optional cursor-window parameters. Unsubscribe using the subscription ID from the subscribe acknowledgement.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    /// - `trades_active` (`trades:active`)
    /// - `trades_completed` (`trades:completed`)
    ///
    /// Related messages:
    /// - `USER_TRADE_UPDATE`
    /// - `USER_TRADE_UPDATE_ERROR`
    /// - `USER_TRADES`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `token` - Address of the token to trade.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_create_buy(
        &self,
        chain: &Chain,
        token: &Address,
        request: &BuyTradeRequest,
        options: Option<RequestOptions>,
    ) -> Result<BuyTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/trade/{}/{}/buy", chain, token.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Requires bearer authentication. Cancels by id: send `swapId` to abort one pending swap, or `tradeId` to abort all pending swaps and remove the trade from the engine. HTTP 200 confirms acceptance only; observe authenticated WebSocket updates for completion or failure.
    ///
    /// ### Live updates
    ///
    /// Cancellation results are delivered asynchronously on authenticated WebSocket streams. Subscribe to `user:{userId}` for `USER_TRADE_UPDATE` and `USER_TRADE_UPDATE_ERROR`, and to `trades:active:{userId}` or `trades:completed:{userId}` for `USER_TRADES` snapshots or updates. Successful cancellations publish an abort-confirmed trade message; failures publish a trade-cancelled error message. Streams remain live until unsubscribed or the connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    /// - `trades_active` (`trades:active`)
    /// - `trades_completed` (`trades:completed`)
    ///
    /// Related messages:
    /// - `USER_TRADE_UPDATE`
    /// - `USER_TRADE_UPDATE_ERROR`
    /// - `USER_TRADES`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `token` - Address of the token to trade.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_cancel(
        &self,
        chain: &Chain,
        token: &Address,
        request: &CancelTradeRequest,
        options: Option<RequestOptions>,
    ) -> Result<CancelTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/trade/{}/{}/cancel", chain, token.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Requires bearer authentication. Returns the authenticated user's completed trades for the specified chain and token in a cursor-paginated list. Each page contains up to 20 trades.
    ///
    /// ### Live updates
    ///
    /// Requires an authenticated WebSocket connection. Subscribe to `trades:completed`, optionally providing `from` window parameters, to receive the authenticated user's completed-trade window. This stream is user-wide rather than filtered by the HTTP `chain` and `token` path, so filter trades client-side when matching this endpoint. The initial window is delivered in the `data` payload of `USER_TRADES`, with window cursors in `meta`; `USER_TRADES_UPDATE` carries updated trade data and update metadata. After authentication, `user:{userId}` is subscribed automatically and may emit `USER_TRADE_UPDATE`; do not subscribe to it separately. Unsubscribe with the relevant subscription acknowledgement's `subId`, or close the connection.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trades_completed` (`trades:completed`)
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `USER_TRADES`
    /// - `USER_TRADES_UPDATE`
    /// - `USER_TRADE_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `token` - Address of the token to trade.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_list_token_completed(
        &self,
        chain: &Chain,
        token: &Address,
        request: &TradeListTokenCompletedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TokenCompletedTradesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/trade/{}/{}/completed", chain, token.0),
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn trade_update_pending_buy_trigger(
        &self,
        chain: &Chain,
        token: &Address,
        swap_id: i64,
        request: &UpdatePendingBuyTriggerRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdatePendingBuyTriggerTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v2/trade/{}/{}/pending-buy/{}/trigger",
                    chain, token.0, swap_id
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The expected output of a BUY or SELL of `amount` now, through the route the
    /// router would take, with the platform fee. Without authentication the fee is
    /// the base fee (or the organization's, on an organization host); with it, the
    /// user's own fee and execution slot.
    ///
    /// The quote is an estimate from a snapshot of pool state. Network fees are
    /// not included (see `fee-estimate`). Solana only.
    ///
    /// ### Live updates
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trade_quote` (`quote:{chain}:{token}`)
    ///
    /// Related messages:
    /// - `TRADE_QUOTE`
    ///
    /// # Arguments
    ///
    /// * `chain` - target chain
    /// * `token` - Token contract address
    /// * `side` - BUY spends `amount` to get the token. SELL spends `amount` of the token.
    /// * `amount` - BUY: in `amountType` units. SELL: in token units.
    /// * `amount_type` - Units of `amount` for a BUY. Defaults to `NATIVE`. SELL amounts are always in token units.
    /// * `currency` - What the user pays with (BUY) or is paid in (SELL). Defaults to `NATIVE`.
    /// * `slippage_pct` - Percentage: `1.0` = 1%. Sets `minAmountOut`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_quote(
        &self,
        chain: &Chain,
        token: &Address,
        request: &TradeQuoteQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TradeQuoteResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/trade/{}/{}/quote", chain, token.0),
                None,
                QueryBuilder::new()
                    .serialize("side", Some(request.side.clone()))
                    .serialize("amount", Some(request.amount.clone()))
                    .serialize("amountType", request.amount_type.clone())
                    .serialize("currency", request.currency.clone())
                    .serialize("slippagePct", request.slippage_pct.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Requests an asynchronous sale from the authenticated user's active trade for the specified chain and token. Send `pct` in percentage points: `50` sells half of the current trade balance, and `100` sells the full balance.
    ///
    /// ### Live updates
    ///
    /// Authenticated WebSocket subscriptions may receive asynchronous trade execution and trade-list updates until unsubscribed or the connection closes. The `user:{userId}` topic emits `USER_TRADE_UPDATE` and `USER_TRADE_UPDATE_ERROR`; the authenticated user's `trades:active` and `trades:completed` topics emit `USER_TRADES` and may use request cursor-window parameters. Unsubscribe with the subscription acknowledgement's `subId`.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    /// - `trades_active` (`trades:active`)
    /// - `trades_completed` (`trades:completed`)
    ///
    /// Related messages:
    /// - `USER_TRADE_UPDATE`
    /// - `USER_TRADE_UPDATE_ERROR`
    /// - `USER_TRADES`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `token` - Address of the token to trade.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_create_sell(
        &self,
        chain: &Chain,
        token: &Address,
        request: &SellTradeRequest,
        options: Option<RequestOptions>,
    ) -> Result<SellTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/trade/{}/{}/sell", chain, token.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Requires bearer authentication. Replaces the fields represented by TradeSettings for the active trade identified by the chain and token. Provide `buyGas`, `sellGas`, `buySlippagePct`, `sellSlippagePct`, `antiMev`, and targets. The position-level buy trigger and every pending conditional buy are preserved. Changes apply to future trade actions and cannot modify completed trades.
    ///
    /// ### Live updates
    ///
    /// Authenticated subscriptions can receive USER_TRADE_UPDATE and USER_TRADE_UPDATE_ERROR on the user topic, plus USER_TRADES refresh events for active and completed trade topics. These events report update success or failure and refreshed trade state. Subscriptions continue until unsubscribed or the connection closes; unsubscribe with the `subId` from the subscribe acknowledgement.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    /// - `trades_active` (`trades:active`)
    /// - `trades_completed` (`trades:completed`)
    ///
    /// Related messages:
    /// - `USER_TRADE_UPDATE`
    /// - `USER_TRADE_UPDATE_ERROR`
    /// - `USER_TRADES`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `token` - Address of the token to trade.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_update_settings(
        &self,
        chain: &Chain,
        token: &Address,
        request: &TradeSettings,
        options: Option<RequestOptions>,
    ) -> Result<UpdateSettingsTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/trade/{}/{}/settings", chain, token.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Adds a validated sell target to the authenticated user's active trade for the specified chain and token.
    ///
    /// ### Live updates
    ///
    /// Subscribe to `user:{userId}` for `USER_TRADE_UPDATE` and `USER_TRADE_UPDATE_ERROR` events, and to the authenticated `trades:active` or `trades:completed` topics for `USER_TRADES` refreshes. Messages continue until you unsubscribe or close the connection; use the subscription acknowledgement `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    /// - `trades_active` (`trades:active`)
    /// - `trades_completed` (`trades:completed`)
    ///
    /// Related messages:
    /// - `USER_TRADE_UPDATE`
    /// - `USER_TRADE_UPDATE_ERROR`
    /// - `USER_TRADES`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `token` - Address of the token to trade.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_add_target(
        &self,
        chain: &Chain,
        token: &Address,
        request: &TradeTargetConfig,
        options: Option<RequestOptions>,
    ) -> Result<AddTargetTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/trade/{}/{}/targets/add", chain, token.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Requires bearer authentication. Removes the specified sell target from the authenticated user's active trade without selling tokens. Returns the updated trade and a `REMOVE_TARGET` execution record.
    ///
    /// ### Live updates
    ///
    /// After successful removal, authenticated subscribers can receive `USER_TRADE_UPDATE` and `USER_TRADES_UPDATE` events with `meta.tradeUpdate` set to `TARGET_REMOVED` on the user, active-trades, and completed-trades topics. Messages include removal details and refreshed trade data; subscriptions remain active until unsubscribed or the connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    /// - `trades_active` (`trades:active`)
    /// - `trades_completed` (`trades:completed`)
    ///
    /// Related messages:
    /// - `USER_TRADE_UPDATE`
    /// - `USER_TRADES_UPDATE`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `token` - Address of the token to trade.
    /// * `id` - Identifier of the sell target to remove.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_remove_target(
        &self,
        chain: &Chain,
        token: &Address,
        id: &TargetId,
        options: Option<RequestOptions>,
    ) -> Result<RemoveTargetTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/trade/{}/{}/targets/remove/{}", chain, token.0, id.0),
                None,
                None,
                options,
            )
            .await
    }

    /// Replaces an existing sell target owned by the authenticated user in the active trade for the specified chain and token. Provide a complete `TAKE_PROFIT` or `STOP_LOSS` configuration and identify the target with `{id}`. The response includes the refreshed active trade and an `UPDATE_TARGET` execution record.
    ///
    /// ### Live updates
    ///
    /// Authenticated WebSocket streams may report this update. Subscribe to `user:{userId}` for `USER_TRADE_UPDATE` and `USER_TRADE_UPDATE_ERROR`, or to the authenticated `trades:active` and `trades:completed` topics for `USER_TRADES`. Subscriptions remain active until unsubscribed or the connection closes; the active and completed trade topics accept optional live-cursor parameters.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    /// - `trades_active` (`trades:active`)
    /// - `trades_completed` (`trades:completed`)
    ///
    /// Related messages:
    /// - `USER_TRADE_UPDATE`
    /// - `USER_TRADE_UPDATE_ERROR`
    /// - `USER_TRADES`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `token` - Address of the token to trade.
    /// * `id` - Identifier of the sell target to replace.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trade_update_target(
        &self,
        chain: &Chain,
        token: &Address,
        id: &TargetId,
        request: &TradeTargetConfig,
        options: Option<RequestOptions>,
    ) -> Result<UpdateTargetTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/trade/{}/{}/targets/update/{}", chain, token.0, id.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
