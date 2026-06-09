use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct AutobuyV2Client {
    pub http_client: HttpClient,
}

impl AutobuyV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn autobuy_list_bots(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<Vec<AutobuyBotResponse>, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/autobuy/bots", None, None, options)
            .await
    }

    pub async fn autobuy_create_bot(
        &self,
        request: &CreateAutobuyBotRequest,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/autobuy/bots",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn autobuy_get_bot(
        &self,
        bot_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<AutobuyBotResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/autobuy/bots/{}", bot_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn autobuy_delete_bot(
        &self,
        bot_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/autobuy/bots/{}", bot_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn autobuy_update_chain_config(
        &self,
        bot_id: &str,
        chain: &SupportedChainName,
        request: &PartialChainAutoBuyConfig,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/autobuy/bots/{}/chain/{}", bot_id, chain),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn autobuy_update_position(
        &self,
        bot_id: &str,
        request: &PartialPosition,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/autobuy/bots/{}/position", bot_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn autobuy_get_bot_stats(
        &self,
        bot_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<AutobuyBotDetailedStatsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/autobuy/bots/{}/stats", bot_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn autobuy_update_bot_status(
        &self,
        bot_id: &str,
        request: &UpdateAutobuyBotStatusRequest,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/autobuy/bots/{}/status", bot_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn autobuy_update_stop_loss(
        &self,
        bot_id: &str,
        request: &UpdateStopLossRequest,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/autobuy/bots/{}/stop-loss", bot_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn autobuy_add_target(
        &self,
        bot_id: &str,
        request: &V2SellTargetType,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/autobuy/bots/{}/target", bot_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn autobuy_delete_target(
        &self,
        bot_id: &str,
        target_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/autobuy/bots/{}/target/{}", bot_id, target_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn autobuy_update_target(
        &self,
        bot_id: &str,
        target_id: &str,
        request: &V2SellTargetType,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/autobuy/bots/{}/target/{}", bot_id, target_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn autobuy_get_bot_active_trades(
        &self,
        bot_id: &str,
        request: &AutobuyGetBotActiveTradesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/autobuy/bots/{}/trades/active", bot_id),
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn autobuy_get_bot_completed_trades(
        &self,
        bot_id: &str,
        request: &AutobuyGetBotCompletedTradesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/autobuy/bots/{}/trades/completed", bot_id),
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn autobuy_get_stats(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<BotStatsResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/autobuy/stats", None, None, options)
            .await
    }

    pub async fn autobuy_get_all_active_trades(
        &self,
        request: &AutobuyGetAllActiveTradesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/autobuy/trades/active",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn autobuy_get_all_completed_trades(
        &self,
        request: &AutobuyGetAllCompletedTradesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/autobuy/trades/completed",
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
