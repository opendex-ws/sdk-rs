use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct PagesV2Client {
    pub http_client: HttpClient,
}

impl PagesV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns an authenticated user's initial bots-page snapshot, including bots, aggregate statistics, watchlist source catalogs, connected wallets, active and completed trades, logs, and balance changes. Sections are loaded concurrently; a section may be `null` if its sub-query fails independently, while successful sections are still returned. Use the dedicated `/v2/bots` endpoints for later pagination, filtering, or bot management.
    ///
    /// ### Live updates
    ///
    /// After subscribing with authentication, the server streams full-state updates for the bot list, aggregate statistics, watchlist source catalogs, user balance, active and completed trades, logs, and balance changes. Where defined, subscription parameters come from the HTTP request body. The authenticated user subscription for balance updates is created automatically. Updates continue until you unsubscribe or close the connection; use the subscription acknowledgement's `subId` to unsubscribe. Messages use the event types `BOTS`, `BOTS_STATS`, `WATCHLIST_SOURCES`, `USER_BALANCE`, `USER_DEPOSIT`, `USER_WITHDRAW`, `BOTS_TRADES`, `BOTS_LOGS`, and `BOTS_BALANCE_CHANGES`.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `bots_list` (`bots:list`)
    /// - `bots_stats` (`bots:stats`)
    /// - `watchlist_sources_all` (`watchlist:sources:all`)
    /// - `watchlist_sources_callers` (`watchlist:sources:callers`)
    /// - `watchlist_sources_tg` (`watchlist:sources:tg`)
    /// - `watchlist_sources_lists` (`watchlist:sources:lists`)
    /// - `watchlist_sources_wallets` (`watchlist:sources:wallets`)
    /// - `user` (`user:{userId}`)
    /// - `bots_trades_active` (`bots:trades:active`)
    /// - `bots_trades_completed` (`bots:trades:completed`)
    /// - `bots_logs` (`bots:logs`)
    /// - `bots_balance_changes` (`bots:balance-changes`)
    ///
    /// Related messages:
    /// - `BOTS`
    /// - `BOTS_STATS`
    /// - `WATCHLIST_SOURCES`
    /// - `USER_BALANCE`
    /// - `USER_DEPOSIT`
    /// - `USER_WITHDRAW`
    /// - `BOTS_TRADES`
    /// - `BOTS_LOGS`
    /// - `BOTS_BALANCE_CHANGES`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn pages_bots(
        &self,
        request: &BotsPageRequest,
        options: Option<RequestOptions>,
    ) -> Result<BotsPageResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/pages/bots",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// First page of the `new`, `graduating`, and `graduated` phases, fetched together. A phase that failed is `null`, with the reason in `meta.sourceFailures`; an empty `tokens` array means it loaded and matched nothing. Use `/v2/scanner/trenches/{phase}` for later pages.
    ///
    /// ### Live updates
    ///
    /// The related page subscription creates live `scanner:trenches` windows for `new`, `graduating`, and `graduated` and streams frames until you unsubscribe or close the WebSocket. Pass the page request’s `sources` settings as subscription parameters to configure those phase windows. Handle `SCANNER_TOKENS` as snapshots and `SCANNER_UPDATE` as token updates, reading payloads from `data`; use `meta.windowId` to distinguish phase windows and the acknowledgment’s `subId` to unsubscribe. For a direct `scanner:trenches` subscription, parameters require `phase`; omitting parameters defaults to `graduating`.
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
    pub async fn pages_memepool(
        &self,
        request: &MemepoolPageRequest,
        options: Option<RequestOptions>,
    ) -> Result<MemepoolPageResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/pages/memepool",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns one page for each of the `new`, `trending` (hot), `topVolume`, and `topGainers` scanner views. The four views are queried independently and concurrently. If one operational query fails, its result is `null` rather than an empty list, while the other results remain available. Authentication is optional.
    ///
    /// ### Live updates
    ///
    /// Related live stream for the four scanner token windows on the `scanner:tokens` topic. Subscribe with the scanner subscription parameters, handle `SCANNER_TOKENS` snapshot and `SCANNER_UPDATE` messages from `data`, and unsubscribe with the `subId` from the subscribe acknowledgement. The stream ends when unsubscribed or when the WebSocket closes. Use `meta.windowId` to distinguish concurrent scanner subscriptions.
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
    pub async fn pages_scanner(
        &self,
        request: &ScannerPageRequest,
        options: Option<RequestOptions>,
    ) -> Result<ScannerPageResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/pages/scanner",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Search scanner tokens by a non-blank text query, using 24-hour metrics by default, or look up up to 50 token or pair keys with fixed 24-hour metrics. These modes are mutually exclusive; the response includes metadata and results, with `results: null` when the source is omitted or fails operationally. Invalid search or lookup parameters return HTTP 400.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn pages_search(
        &self,
        request: &SearchPageRequest,
        options: Option<RequestOptions>,
    ) -> Result<SearchPageResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/pages/search",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns the requested token’s initial terminal data, including token details, swaps, holders, top traders, candles, developer tokens, safety information, and token-call data. Sections may be `null` when their individual loads fail; use the dedicated `/v2/token` endpoints for later pagination or filter changes.
    ///
    /// ### Live updates
    ///
    /// Subscribe to `page:terminal:{chain}:{address}` for live updates for the token. You may include the optional `TerminalPageRequest` parameters. Frames use events including `TOKEN_STATS`, `TOKEN_SWAPS`, `TOKEN_HOLDER_COUNT`, `TOKEN_HOLDER_BALANCES`, `TOKEN_HOLDERS_CHANGE`, `TOKEN_HOLDERS`, `TOKEN_TOP_TRADERS`, `TOKEN_CANDLE`, `TOKEN_DEV_TOKENS`, `TOKEN_SAFETY`, `TOKEN_FEED_CALL`, `TOKEN_FEED_UPDATE`, and `TOKEN_FEED`. The subscription remains active until you unsubscribe or close the WebSocket; use the subscribe acknowledgement's `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `page_terminal` (`page:terminal:{chain}:{address}`)
    ///
    /// Related messages:
    /// - `TOKEN_STATS`
    /// - `TOKEN_SWAPS`
    /// - `TOKEN_HOLDER_COUNT`
    /// - `TOKEN_HOLDER_BALANCES`
    /// - `TOKEN_HOLDERS_CHANGE`
    /// - `TOKEN_HOLDERS`
    /// - `TOKEN_TOP_TRADERS`
    /// - `TOKEN_CANDLE`
    /// - `TOKEN_DEV_TOKENS`
    /// - `TOKEN_SAFETY`
    /// - `TOKEN_FEED_CALL`
    /// - `TOKEN_FEED_UPDATE`
    /// - `TOKEN_FEED`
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
    pub async fn pages_terminal(
        &self,
        chain: &Chain,
        address: &Address,
        request: &TerminalPageRequest,
        options: Option<RequestOptions>,
    ) -> Result<TerminalPageResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/pages/terminal/{}/{}", chain, address.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Initial snapshot for the trading page: active and completed trades, S1-S3 presets, settings, and wallets. Send `{}` when no options are needed. The two trade lists paginate independently, 20 per page. A section that failed to load is `null`, with the reason in `meta.sourceFailures`; an empty section loaded fine and has no data. Use the `/v2/trade` endpoints for pagination and updates.
    ///
    /// ### Live updates
    ///
    /// Authenticated live updates are available after subscribing to the related topics. The user topic can emit `USER_TRADE_UPDATE`, `USER_TRADE_UPDATE_ERROR`, `USER_BALANCE`, `USER_DEPOSIT`, `USER_WITHDRAW`, `TRADE_PRESETS`, and `USER_SETTINGS`; the active and completed trade topics emit `USER_TRADES` windows. Trade-window subscriptions accept optional `startCursor` and `endCursor` values, but `startCursor` requires `endCursor`. Keep the `subId` from the `subscribed` acknowledgement to unsubscribe, or close the WebSocket to stop updates. Authentication is required.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    /// - `trades_active` (`trades:active`)
    /// - `trades_completed` (`trades:completed`)
    /// - `trade_presets` (`trade:presets`)
    /// - `user_settings` (`user:settings`)
    ///
    /// Related messages:
    /// - `USER_TRADE_UPDATE`
    /// - `USER_TRADE_UPDATE_ERROR`
    /// - `USER_TRADES`
    /// - `USER_BALANCE`
    /// - `USER_DEPOSIT`
    /// - `USER_WITHDRAW`
    /// - `TRADE_PRESETS`
    /// - `USER_SETTINGS`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn pages_trading(
        &self,
        request: &TradingPageRequest,
        options: Option<RequestOptions>,
    ) -> Result<TradingPageResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/pages/trading",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Initial snapshot for the user page: profile, wallets and balances, favourites, settings, referral code, and commission summary. Each section loads independently, so one that fails is `null` while the rest still return. Telegram login status and managed chats come from the watchlist page, not this one.
    ///
    /// ### Live updates
    ///
    /// The authenticated `page:user` live alias provides profile, wallet balances, favourites, settings, referral code, commission summary, and confirmed reward-claim events. Authentication automatically subscribes to `user:{userId}`; you can also subscribe to `user:profile`, `user:favourites`, `user:settings`, `referral:code`, and `referral:commissions_summary`. Events continue until you unsubscribe or the WebSocket closes. Use the `subId` from the subscribe acknowledgement to unsubscribe. Telegram login status and managed chats are available through `page:watchlist`, not this alias.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    /// - `user_profile` (`user:profile`)
    /// - `user_favourites` (`user:favourites`)
    /// - `user_settings` (`user:settings`)
    /// - `referral_code` (`referral:code`)
    /// - `referral_commissions_summary` (`referral:commissions_summary`)
    ///
    /// Related messages:
    /// - `USER_PROFILE`
    /// - `USER_BALANCE`
    /// - `USER_DEPOSIT`
    /// - `USER_WITHDRAW`
    /// - `USER_FAVOURITES`
    /// - `USER_SETTINGS`
    /// - `REFERRAL_CODE`
    /// - `REFERRAL_COMMISSIONS_SUMMARY`
    /// - `REWARDS_CLAIMED_CONFIRMED`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn pages_user(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<UserPageResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/pages/user", None, None, options)
            .await
    }

    /// Returns the authenticated user's managed and connected wallets, per-asset balances, aggregate USD value in `wallets.totalAssetsUsd`, and page metadata. Send a valid Bearer JWT. Commission information is not included; use `page:user` or `/v2/referral/commissions/summary`.
    ///
    /// ### Live updates
    ///
    /// After connecting, authenticate with `{ "type": "auth", "token": "<jwt>" }`. Successful authentication automatically subscribes you to `user:{userId}` and returns a `subId`; read updated wallet data from the `data` field of `USER_BALANCE` broadcasts, and confirmed deposit or withdraw data from `USER_DEPOSIT` and `USER_WITHDRAW`. Updates continue until you unsubscribe with that `subId` or close the connection. Withdraw destinations and fee rates have no direct events.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `USER_BALANCE`
    /// - `USER_DEPOSIT`
    /// - `USER_WITHDRAW`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn pages_wallet(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<WalletPageResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/pages/wallet", None, None, options)
            .await
    }

    /// Starts or completes Solana wallet authentication and returns either a signing challenge or an authenticated wallet-page response.
    ///
    /// ### Live updates
    ///
    /// After a successful signed login, authenticate the WebSocket with the returned JWT. Authentication automatically subscribes the connection to `user:{userId}`, where balance updates are sent as `USER_BALANCE` events and confirmed transfers as `USER_DEPOSIT` and `USER_WITHDRAW`. The subscription remains active until you unsubscribe or close the connection.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `USER_BALANCE`
    /// - `USER_DEPOSIT`
    /// - `USER_WITHDRAW`
    ///
    /// # Arguments
    ///
    /// * `request_challenge` - Selects the authentication step and defaults to `false`. Set it to `true` to request a Solana wallet-signing challenge with an address-only body; sign the returned `message` and submit that exact message, its `challengeId`, and the signature in a subsequent request with this parameter omitted or set to `false` to receive a JWT token.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn pages_wallet_connect(
        &self,
        request: &WalletConnectRequest,
        options: Option<RequestOptions>,
    ) -> Result<WalletConnectResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/pages/wallet",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                QueryBuilder::new()
                    .bool("requestChallenge", request.request_challenge.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Initial watchlist feeds, source catalogs, and rankings for the `all`, `callers`, `tg`, `lists`, and `wallets` families. Authenticated responses also carry Telegram login status and managed chats; `tgChats` is not the same as the Telegram source catalog in `sources.tg`. The body is required but `{}` is valid, and omitted descriptors use their defaults. Unauthenticated callers get public caller data only.
    ///
    /// ### Live updates
    ///
    /// After subscribing, related topics emit replacement-state updates until you unsubscribe or close the WebSocket. Events include `WATCHLIST_FEED`, `WATCHLIST_SOURCES`, `WATCHLIST_RANKING`, `USER_TG_STATUS`, `WATCHLIST_TG_CHATS`, `WATCHLIST_TG_CHAT_SENDERS`, and `WATCHLIST_TG_CHAT_TOPICS`. The caller feed topic `watchlist:callers` is public; list, wallet, Telegram, authenticated-user, and per-chat sender/topic subscriptions require authentication. `USER_TG_STATUS` and `WATCHLIST_TG_CHATS` use the authenticated `user:{userId}` topic. Subscribe to selected-chat catalogs with an integer `chatId` using `watchlist:tg_chats:{chatId}:senders` and/or `watchlist:tg_chats:{chatId}:topics`. Unsubscribe with the `subId` returned in the subscribe acknowledgement.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `watchlist_callers` (`watchlist:callers`)
    /// - `watchlist_lists` (`watchlist:lists`)
    /// - `watchlist_wallets` (`watchlist:wallets`)
    /// - `watchlist_tg` (`watchlist:tg`)
    /// - `user` (`user:{userId}`)
    /// - `watchlist_tg_chat_senders` (`watchlist:tg_chats:{chatId}:senders`)
    /// - `watchlist_tg_chat_topics` (`watchlist:tg_chats:{chatId}:topics`)
    ///
    /// Related messages:
    /// - `WATCHLIST_FEED`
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
    pub async fn pages_watchlist(
        &self,
        request: &WatchlistPageRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistPageResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/pages/watchlist",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
