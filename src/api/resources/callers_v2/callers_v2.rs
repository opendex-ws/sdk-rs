use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct CallersV2Client {
    pub http_client: HttpClient,
}

impl CallersV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn callers_list_builtin(
        &self,
        request: &CallersListBuiltinQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedBuiltinCallerResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/callers/builtin",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns a ranked list of callers with their trading performance stats (win rate, returns, top calls, win distribution).
    ///
    /// Covers all caller types: built-in callers, user-connected Telegram chats, custom user lists, and copytrade wallets.
    ///
    /// ## Filters
    /// - **`filter`** (required): `TOP` returns the best-performing callers globally. `NEW` returns recently added callers. `ACTIVE` returns callers that have an active autobuy/copytrade bot.
    /// - **`sources`**: Restrict results to specific caller types. Omit to include all types.
    /// - **`timeframe`**: Limit stats to calls made within this many days (1, 3, 7, or 30).
    /// - **`builtinOnly`**: When `true`, returns only built-in callers. Authenticated users can use this to get the same global leaderboard that unauthenticated users see. When `false` or omitted, authenticated users see their own callers.
    ///
    /// ## Authentication
    /// - All filters work without auth — unauthenticated requests always return built-in callers only.
    /// - `NEW` and `ACTIVE` filters require authentication to see user-specific callers.
    /// - Authenticated users can pass `builtinOnly=true` to any filter to get built-in callers instead of their own.
    ///
    /// # Arguments
    ///
    /// * `builtin_only` - When `true`, returns only built-in callers regardless of authentication (`builtinOnly` in the API).
    /// This lets authenticated users access the same global leaderboard that unauthenticated users see.
    /// When `false` or omitted, authenticated users see their own callers (Telegram connections, user lists, copytrade wallets, etc.).
    /// Unauthenticated requests always return built-in callers regardless of this flag.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn callers_leaderboard(
        &self,
        request: &CallersLeaderboardQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedLeaderboardResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/callers/leaderboard",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .serialize("filter", Some(request.filter.clone()))
                    .serialize_array("sources", request.sources.clone())
                    .serialize("sortBy", request.sort_by.clone())
                    .bool("sortDesc", request.sort_desc.clone())
                    .serialize("timeframe", request.timeframe.clone())
                    .float("minWinrate", request.min_winrate.clone())
                    .float("maxWinrate", request.max_winrate.clone())
                    .int("minCalls", request.min_calls.clone())
                    .int("maxCalls", request.max_calls.clone())
                    .int("minPerformanceScore", request.min_performance_score.clone())
                    .int("maxPerformanceScore", request.max_performance_score.clone())
                    .bool("builtinOnly", request.builtin_only.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn callers_list_senders(
        &self,
        request: &CallersListSendersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedCallerSenderResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/callers/senders",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn callers_list_telegram_chats(
        &self,
        request: &CallersListTelegramChatsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedTelegramChatCallerResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/callers/telegram-chats",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn callers_list_user_lists(
        &self,
        request: &CallersListUserListsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedUserListCallerResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/callers/user-lists",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn callers_list_wallets(
        &self,
        request: &CallersListWalletsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedWalletCallerResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/callers/wallets",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }
}
