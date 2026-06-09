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

    pub async fn trade_list_active(
        &self,
        request: &TradeListActiveQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/trade/active",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .serialize("token", request.token.clone())
                    .serialize("chain", request.chain.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn trade_list_completed(
        &self,
        request: &TradeListCompletedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedTradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/trade/completed",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .serialize("token", request.token.clone())
                    .serialize("chain", request.chain.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn trade_create_buy(
        &self,
        chain: &SupportedChainName,
        request: &CreateBuyRequest,
        options: Option<RequestOptions>,
    ) -> Result<TradeIdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/trade/{}/buy", chain),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn trade_get_fee_estimate(
        &self,
        chain: &SupportedChainName,
        request: &TradeGetFeeEstimateQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<FeeEstimateResponse, ApiError> {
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

    pub async fn trade_create_sell(
        &self,
        chain: &SupportedChainName,
        request: &CreateSellRequest,
        options: Option<RequestOptions>,
    ) -> Result<TradeIdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/trade/{}/sell", chain),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn trade_get(
        &self,
        trade_id: i64,
        options: Option<RequestOptions>,
    ) -> Result<TradeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/trade/{}", trade_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn trade_abort(
        &self,
        trade_id: i64,
        options: Option<RequestOptions>,
    ) -> Result<TradeIdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/trade/{}/abort", trade_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn trade_dismiss(
        &self,
        trade_id: i64,
        options: Option<RequestOptions>,
    ) -> Result<TradeIdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/trade/{}/dismiss", trade_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn trade_update_position(
        &self,
        trade_id: i64,
        request: &PartialPosition,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/trade/{}/position", trade_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn trade_update_stop_loss(
        &self,
        trade_id: i64,
        request: &UpdateStopLossRequest,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/trade/{}/stop-loss", trade_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn trade_add_target(
        &self,
        trade_id: i64,
        request: &V2SellTargetType,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/trade/{}/target", trade_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn trade_delete_target(
        &self,
        trade_id: i64,
        target_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/trade/{}/target/{}", trade_id, target_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn trade_update_target(
        &self,
        trade_id: i64,
        target_id: &str,
        request: &V2SellTargetType,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/trade/{}/target/{}", trade_id, target_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
