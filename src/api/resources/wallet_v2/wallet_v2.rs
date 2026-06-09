use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct WalletV2Client {
    pub http_client: HttpClient,
}

impl WalletV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn wallet_leaderboard(
        &self,
        request: &WalletLeaderboardQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<LeaderboardResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/wallet/leaderboard",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .serialize("timeRange", Some(request.time_range.clone()))
                    .serialize("chain", Some(request.chain.clone()))
                    .float("minPnl", request.min_pnl.clone())
                    .float("maxPnl", request.max_pnl.clone())
                    .float("minWinRate", request.min_win_rate.clone())
                    .float("maxWinRate", request.max_win_rate.clone())
                    .int("minBuys", request.min_buys.clone())
                    .int("maxBuys", request.max_buys.clone())
                    .int("minSells", request.min_sells.clone())
                    .int("maxSells", request.max_sells.clone())
                    .int(
                        "minLastSwapMinutesAgo",
                        request.min_last_swap_minutes_ago.clone(),
                    )
                    .int(
                        "maxLastSwapMinutesAgo",
                        request.max_last_swap_minutes_ago.clone(),
                    )
                    .serialize("walletAddress", request.wallet_address.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn wallet_overview(
        &self,
        chain: &SupportedChainName,
        address: &Address,
        request: &WalletOverviewQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WalletOverviewResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/wallet/{}/{}", chain, address.0),
                None,
                QueryBuilder::new()
                    .serialize("timeRange", Some(request.time_range.clone()))
                    .build(),
                options,
            )
            .await
    }

    pub async fn wallet_swaps(
        &self,
        chain: &SupportedChainName,
        address: &Address,
        request: &WalletSwapsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedWalletSwapResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/wallet/{}/{}/swaps", chain, address.0),
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn v2wallet_tokens(
        &self,
        chain: &SupportedChainName,
        address: &Address,
        request: &V2WalletTokensQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WalletTokensResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/wallet/{}/{}/tokens", chain, address.0),
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .serialize("timeRange", Some(request.time_range.clone()))
                    .bool("isActive", request.is_active.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn wallet_token_pnl(
        &self,
        chain: &SupportedChainName,
        address: &Address,
        token: &Address,
        request: &WalletTokenPnlQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WalletTokenPnlDetailResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/wallet/{}/{}/tokens/{}/pnl", chain, address.0, token.0),
                None,
                QueryBuilder::new()
                    .serialize("timeRange", Some(request.time_range.clone()))
                    .build(),
                options,
            )
            .await
    }

    pub async fn wallet_token_swaps(
        &self,
        chain: &SupportedChainName,
        address: &Address,
        token: &Address,
        request: &WalletTokenSwapsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedTokenSwapResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/wallet/{}/{}/tokens/{}/swaps", chain, address.0, token.0),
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
