use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct WatchlistV2Client {
    pub http_client: HttpClient,
}

impl WatchlistV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn watchlist_get_builtin_calls(
        &self,
        request: &WatchlistGetBuiltinCallsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistCallResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/watchlist/builtin",
                None,
                QueryBuilder::new()
                    .string("callerId", request.caller_id.clone())
                    .serialize("minPrice", request.min_price.clone())
                    .serialize("maxPrice", request.max_price.clone())
                    .serialize("minMultiplier", request.min_multiplier.clone())
                    .serialize("maxMultiplier", request.max_multiplier.clone())
                    .serialize("minMarketcap", request.min_marketcap.clone())
                    .serialize("maxMarketcap", request.max_marketcap.clone())
                    .serialize_array("chains", request.chains.clone())
                    .int("limit", request.limit.clone())
                    .int("cursorTimestamp", request.cursor_timestamp.clone())
                    .serialize("swapType", request.swap_type.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn watchlist_get_calls(
        &self,
        watchlist_type: &WatchlistType,
        request: &WatchlistGetCallsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WatchlistCallResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/watchlist/{}", watchlist_type),
                None,
                QueryBuilder::new()
                    .string("callerId", request.caller_id.clone())
                    .serialize("minPrice", request.min_price.clone())
                    .serialize("maxPrice", request.max_price.clone())
                    .serialize("minMultiplier", request.min_multiplier.clone())
                    .serialize("maxMultiplier", request.max_multiplier.clone())
                    .serialize("minMarketcap", request.min_marketcap.clone())
                    .serialize("maxMarketcap", request.max_marketcap.clone())
                    .serialize_array("chains", request.chains.clone())
                    .int("limit", request.limit.clone())
                    .int("cursorTimestamp", request.cursor_timestamp.clone())
                    .serialize("swapType", request.swap_type.clone())
                    .build(),
                options,
            )
            .await
    }
}
