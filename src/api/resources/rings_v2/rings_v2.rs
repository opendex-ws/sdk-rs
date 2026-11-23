use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct RingsV2Client {
    pub http_client: HttpClient,
}

impl RingsV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// ### Live updates
    ///
    /// Live privacy-ring activity is available on `rings:feed`.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `rings_feed` (`rings:feed`)
    ///
    /// Related messages:
    /// - `RINGS_FEED_ROW`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn rings_feed(
        &self,
        request: &RingsFeedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<RingsFeedResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/rings/feed",
                None,
                QueryBuilder::new()
                    .serialize("kind", request.kind.clone())
                    .serialize("asset", request.asset.clone())
                    .string("minAmount", request.min_amount.clone())
                    .string("wallet", request.wallet.clone())
                    .bool("hideBots", request.hide_bots.clone())
                    .string("from", request.from.clone())
                    .string("to", request.to.clone())
                    .string("cursor", request.cursor.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn rings_funnel(
        &self,
        request: &RingsFunnelQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<RingsFunnelResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/rings/funnel",
                None,
                QueryBuilder::new()
                    .string("from", request.from.clone())
                    .string("to", request.to.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn rings_hours(
        &self,
        request: &RingsHoursQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<RingsHoursResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/rings/hours",
                None,
                QueryBuilder::new()
                    .string("from", request.from.clone())
                    .string("to", request.to.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn rings_links(
        &self,
        request: &RingsLinksQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<RingsLinksResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/rings/links",
                None,
                QueryBuilder::new()
                    .string("from", request.from.clone())
                    .string("to", request.to.clone())
                    .serialize("minLabel", request.min_label.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn rings_receivers(
        &self,
        request: &RingsReceiversQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ReceiversBody, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/rings/receivers",
                None,
                QueryBuilder::new()
                    .string("from", request.from.clone())
                    .string("to", request.to.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn rings_senders(
        &self,
        request: &RingsSendersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<SendersBody, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/rings/senders",
                None,
                QueryBuilder::new()
                    .string("from", request.from.clone())
                    .string("to", request.to.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn rings_series(
        &self,
        request: &RingsSeriesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<RingsSeriesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/rings/series",
                None,
                QueryBuilder::new()
                    .string("from", request.from.clone())
                    .string("to", request.to.clone())
                    .serialize("bucket", request.bucket.clone())
                    .bool("hideBots", request.hide_bots.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn rings_sizes(
        &self,
        request: &RingsSizesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<RingsSizesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/rings/sizes",
                None,
                QueryBuilder::new()
                    .string("from", request.from.clone())
                    .string("to", request.to.clone())
                    .serialize("asset", request.asset.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn rings_summary(
        &self,
        request: &RingsSummaryQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<RingsSummaryResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/rings/summary",
                None,
                QueryBuilder::new()
                    .string("from", request.from.clone())
                    .string("to", request.to.clone())
                    .bool("hideBots", request.hide_bots.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn rings_wallet(
        &self,
        address: &str,
        options: Option<RequestOptions>,
    ) -> Result<RingsWalletResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/rings/wallet/{}", address),
                None,
                None,
                options,
            )
            .await
    }
}
