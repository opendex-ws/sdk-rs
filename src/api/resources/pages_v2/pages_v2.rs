use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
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

    /// Returns the user's autobuy and copytrade bots, aggregate stats per bot, source catalogs for bot creation (built-in callers, Telegram chats, user lists, tracked wallets), connected wallets, copy wallets, and the first page of active/completed positions across all bots of each type. All queries run concurrently. Requires authentication. Each field is nullable. Use `/v2/autobuy` and `/v2/copytrade` endpoints for bot management and position pagination.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn pages_autobots(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<AutobotsPageResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/pages/autobots", None, None, options)
            .await
    }

    /// Returns the first page of each bonding-curve phase (new, graduating, graduated) concurrently. Each field is nullable. Use `/v2/scanner/trenches?phase=...` for pagination within a specific phase.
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
        options: Option<RequestOptions>,
    ) -> Result<MemepoolPageResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/pages/memepool", None, None, options)
            .await
    }

    /// Returns the first page of each scanner tab (new, hot, volume, gainers) using default filters. All four queries execute concurrently. Each field is nullable — if one tab fails, the others still return. Use `/v2/scanner` endpoints for custom filters or pagination.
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
        options: Option<RequestOptions>,
    ) -> Result<ScannerPageResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/pages/scanner", None, None, options)
            .await
    }

    /// Aggregates token info, stats, trades, traders, holders, candles, dev tokens, safety, and caller signals into a single response. Each field is nullable — individual sub-call failures do not fail the entire request. Designed for initial page load; use the dedicated `/v2/token` endpoints for subsequent pagination or filter changes.
    ///
    /// # Arguments
    ///
    /// * `chain` - Blockchain network (e.g. solana)
    /// * `address` - Token contract address
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn pages_terminal(
        &self,
        chain: &SupportedChainName,
        address: &Address,
        options: Option<RequestOptions>,
    ) -> Result<TerminalPageResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/pages/terminal/{}/{}", chain, address.0),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns the first page of active and completed trades, the user's trade config presets, the default trade config (if set), settings, and connected wallets. All queries run concurrently. Requires authentication. Each field is nullable. The `defaultTradeConfig` is the preset used as fallback when buying without explicit `configId` or `position`. Use `/v2/trade` endpoints for pagination or token-specific filtering.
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
        options: Option<RequestOptions>,
    ) -> Result<TradingPageResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/pages/trading", None, None, options)
            .await
    }

    /// Aggregates profile (stats, PnL, rank), wallets, favourites, trade config presets, settings, referral code, commission summary, fee rates for all chains (ETH, SOL, BASE, BSC), Telegram login status, and Telegram chats into a single response. Requires authentication. Each field is nullable — individual sub-call failures do not fail the entire request. Use the dedicated endpoints for pagination, mutations, or per-resource actions.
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

    /// Returns the authenticated user's connected wallets with per-token balances, the aggregate total value across all wallets, referral commission withdraw destinations (current + legacy fee balances merged), and fee rates for all supported chains. All sub-queries run concurrently. Requires authentication.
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

    /// Authenticates via a Solana signed message by forwarding the request to the auth-backend (`POST /auth/login-sol-legacy` with `x-org-id` from the gateway). On success, returns the JWT `token` along with the same wallet page payload as `GET /v2/pages/wallet`: connected wallets with balances, aggregate `totalValueUsd`, referral commission `withdrawDestinations`, and per-chain fee rates.
    ///
    /// The `x-org-id` header is injected by the gateway based on the request domain — the frontend does not need to send it explicitly.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn pages_wallet_connect(
        &self,
        request: &WalletConnectRequest,
        options: Option<RequestOptions>,
    ) -> Result<WalletPageResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/pages/wallet",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns the watchlist feed for each tab (callers, copy-trade, telegram, user-list), the source catalogs for picker UIs (built-in callers, Telegram chats, user lists, tracked wallets), and the user's Telegram login status. All queries run concurrently. Each field is nullable. Unauthenticated requests receive only `callers` and `builtinCallers`. Use `/v2/watchlist` and `/v2/callers` endpoints for pagination or filtering.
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
        options: Option<RequestOptions>,
    ) -> Result<WatchlistPageResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/pages/watchlist", None, None, options)
            .await
    }
}
