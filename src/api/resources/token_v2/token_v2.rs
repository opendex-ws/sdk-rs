use crate::api::*;
use crate::{ApiError, ByteStream, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct TokenV2Client {
    pub http_client: HttpClient,
}

impl TokenV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Proxied token image with CDN fallback chain. Responses are cached for 10 minutes.
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain name
    /// * `address` - Token contract address
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Streaming file download (use .into_bytes() to collect or stream chunks)
    pub async fn token_image(
        &self,
        chain: &SupportedChainName,
        address: &Address,
        options: Option<RequestOptions>,
    ) -> Result<ByteStream, ApiError> {
        self.http_client
            .execute_stream_request(
                Method::GET,
                &format!("v2/token/image/{}/{}", chain, address.0),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn token_multi(
        &self,
        request: &MultiTokenRequest,
        options: Option<RequestOptions>,
    ) -> Result<MultiTokenResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/token/multi",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn token_overview(
        &self,
        chain: &SupportedChainName,
        address: &str,
        options: Option<RequestOptions>,
    ) -> Result<TokenInfoResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}", chain, address),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn token_calls(
        &self,
        chain: &SupportedChainName,
        address: &str,
        request: &TokenCallsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TokenCallsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/calls", chain, address),
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn token_candles(
        &self,
        chain: &SupportedChainName,
        address: &str,
        request: &TokenCandlesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CandlesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/candles", chain, address),
                None,
                QueryBuilder::new()
                    .serialize("frame", Some(request.frame.clone()))
                    .int("to", request.to.clone())
                    .int("count", request.count.clone())
                    .bool("marketcap", request.marketcap.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn token_dev_tokens(
        &self,
        chain: &SupportedChainName,
        address: &str,
        options: Option<RequestOptions>,
    ) -> Result<DevTokensResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/dev-tokens", chain, address),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn token_holders(
        &self,
        chain: &SupportedChainName,
        address: &str,
        request: &TokenHoldersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<HoldersResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/holders", chain, address),
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn token_pairs(
        &self,
        chain: &SupportedChainName,
        address: &str,
        options: Option<RequestOptions>,
    ) -> Result<PairsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/pairs", chain, address),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn token_safety(
        &self,
        chain: &SupportedChainName,
        address: &str,
        options: Option<RequestOptions>,
    ) -> Result<SafetyResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/safety", chain, address),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn token_stats(
        &self,
        chain: &SupportedChainName,
        address: &str,
        options: Option<RequestOptions>,
    ) -> Result<StandaloneStatsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/stats", chain, address),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn token_traders(
        &self,
        chain: &SupportedChainName,
        address: &str,
        request: &TokenTradersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TradersResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/traders", chain, address),
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .serialize("timeRange", request.time_range.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn token_trades(
        &self,
        chain: &SupportedChainName,
        address: &str,
        request: &TokenTradesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TradesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/token/{}/{}/trades", chain, address),
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .serialize("type", request.r#type.clone())
                    .float("minUsd", request.min_usd.clone())
                    .float("maxUsd", request.max_usd.clone())
                    .string("maker", request.maker.clone())
                    .bool("includeOutlier", request.include_outlier.clone())
                    .build(),
                options,
            )
            .await
    }
}
