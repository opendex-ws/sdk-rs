use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct ReferralV2Client {
    pub http_client: HttpClient,
}

impl ReferralV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn referral_cashback(
        &self,
        request: &WithdrawRequest,
        options: Option<RequestOptions>,
    ) -> Result<WithdrawResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/referral/cashback",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn referral_get_code(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<ReferralCodeResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/referral/code", None, None, options)
            .await
    }

    pub async fn referral_get_commissions(
        &self,
        request: &ReferralGetCommissionsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedCommissionResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/referral/commissions",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn referral_get_commissions_summary(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<CommissionSummaryResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/referral/commissions/summary",
                None,
                None,
                options,
            )
            .await
    }

    pub async fn referral_get_fee_rate(
        &self,
        request: &ReferralGetFeeRateQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<FeeRateResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/referral/fee-rate",
                None,
                QueryBuilder::new()
                    .serialize("chain", Some(request.chain.clone()))
                    .build(),
                options,
            )
            .await
    }

    pub async fn referral_get_referrer(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<ReferrerResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/referral/referrer", None, None, options)
            .await
    }

    pub async fn referral_set_referrer(
        &self,
        request: &SetReferrerRequest,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                "v2/referral/referrer",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn referral_resolve_code(
        &self,
        request: &ReferralResolveCodeQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ResolvedReferralResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/referral/resolve",
                None,
                QueryBuilder::new()
                    .string("code", request.code.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn referral_withdraw(
        &self,
        request: &WithdrawRequest,
        options: Option<RequestOptions>,
    ) -> Result<WithdrawResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/referral/withdraw",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
