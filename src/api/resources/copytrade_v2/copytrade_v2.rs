use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct CopytradeV2Client {
    pub http_client: HttpClient,
}

impl CopytradeV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn copytrade_list_bots(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<Vec<CopytradeBotResponse>, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/copytrade/bots", None, None, options)
            .await
    }

    pub async fn copytrade_create_bot(
        &self,
        request: &CreateCopytradeBotRequest,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/copytrade/bots",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn copytrade_get_bot(
        &self,
        bot_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<CopytradeBotResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/copytrade/bots/{}", bot_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn copytrade_delete_bot(
        &self,
        bot_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/copytrade/bots/{}", bot_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn copytrade_update_amount(
        &self,
        bot_id: &str,
        request: &UpdateCopyAmountRequest,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/copytrade/bots/{}/amount", bot_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn copytrade_update_position(
        &self,
        bot_id: &str,
        request: &PartialPosition,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/copytrade/bots/{}/position", bot_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn copytrade_get_bot_stats(
        &self,
        bot_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<CopytradeBotDetailedStatsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/copytrade/bots/{}/stats", bot_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn copytrade_update_bot_status(
        &self,
        bot_id: &str,
        request: &UpdateCopytradeBotStatusRequest,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/copytrade/bots/{}/status", bot_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn copytrade_update_stop_loss(
        &self,
        bot_id: &str,
        request: &UpdateStopLossRequest,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/copytrade/bots/{}/stop-loss", bot_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn copytrade_add_target(
        &self,
        bot_id: &str,
        request: &V2SellTargetType,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/copytrade/bots/{}/target", bot_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn copytrade_delete_target(
        &self,
        bot_id: &str,
        target_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/copytrade/bots/{}/target/{}", bot_id, target_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn copytrade_update_target(
        &self,
        bot_id: &str,
        target_id: &str,
        request: &V2SellTargetType,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/copytrade/bots/{}/target/{}", bot_id, target_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn copytrade_get_bot_active_trades(
        &self,
        bot_id: &str,
        request: &CopytradeGetBotActiveTradesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/copytrade/bots/{}/trades/active", bot_id),
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn copytrade_get_bot_completed_trades(
        &self,
        bot_id: &str,
        request: &CopytradeGetBotCompletedTradesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/copytrade/bots/{}/trades/completed", bot_id),
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn copytrade_get_stats(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<BotStatsResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/copytrade/stats", None, None, options)
            .await
    }

    pub async fn copytrade_get_all_active_trades(
        &self,
        request: &CopytradeGetAllActiveTradesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/copytrade/trades/active",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn copytrade_get_all_completed_trades(
        &self,
        request: &CopytradeGetAllCompletedTradesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/copytrade/trades/completed",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn copytrade_list_wallets(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<Vec<CopyWalletResponse>, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/copytrade/wallets", None, None, options)
            .await
    }

    pub async fn copytrade_add_wallet(
        &self,
        request: &AddCopyWalletRequest,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/copytrade/wallets",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn copytrade_bulk_add_wallets(
        &self,
        request: &BulkAddCopyWalletsRequest,
        options: Option<RequestOptions>,
    ) -> Result<BulkAddResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/copytrade/wallets/bulk",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn copytrade_remove_wallet(
        &self,
        wallet_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/copytrade/wallets/{}", wallet_id),
                None,
                None,
                options,
            )
            .await
    }
}
