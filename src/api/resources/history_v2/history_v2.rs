use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct HistoryV2Client {
    pub http_client: HttpClient,
}

impl HistoryV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Short-lived download links for swaps and for 1-second and 5-second candles older than 30 days. GET /v2/token/{chain}/{address}/candles and GET /v2/token/{chain}/{address}/swaps serve the last 30 days. A 1s or 5s candle request older than 30 days, or a swaps request with from older than 30 days, returns 422 HISTORY_DOWNLOAD_REQUIRED. Use this route for that older range. 15-second candles and coarser stay on the candles route, including bars older than 30 days. `coverageStart` is the earliest unix second this chain serves here, or `null` when the chain has nothing here yet. Each file covers `windowStart` to `windowEnd` and every pair on the chain. Keep the rows whose pair_address you want. A swaps file has one row per swap: id, timestamp (microseconds, UTC), address_to, address_from, pair_address, router_address, deploy_block, token0_address, token1_address, amount_token0, amount_token1, price_token0, price_token1, price_token0_usd, price_token1_usd, transaction_hash, token_in_address, log_place_in_block, is_outlier, transaction_signer, program_id, amount_token0_unformatted, amount_token1_unformatted, usd_balance, trade_type, transaction_fee_usd, tx_place_percent, is_builder, since_first_swap_blocks, gas_fee_usd, mev_fee_usd, platform_fee_usd, creator_fee_usd, cashback_usd. Amounts and prices are decimal strings. A candle file has bucket (microseconds, UTC), pair_address, open, high, low, close, and volume as decimal strings. url is an HTTPS GET. Send no Authorization header. The link stops working at `expiresAt`, 15 minutes after this response. Check the downloaded body against sha256. from and to are unix seconds. The span is at most 24 hours, and to must be at or before now minus 30 days. A range that includes the last 30 days returns 422 LIVE_DATA_WINDOW. Use the token routes for the recent part and this route for the older part. A from before `coverageStart` returns 400. Parts of the span that are not available yet are listed in missing.
    ///
    /// # Arguments
    ///
    /// * `from` - Inclusive range start, unix seconds.
    /// * `to` - Exclusive range end, unix seconds. Must be at or before now minus 30 days.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn history_downloads(
        &self,
        request: &HistoryDownloadsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<HistoryDownloadsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/history/downloads",
                None,
                QueryBuilder::new()
                    .serialize("chain", Some(request.chain.clone()))
                    .serialize("kind", Some(request.kind.clone()))
                    .int("from", request.from.clone())
                    .int("to", request.to.clone())
                    .build(),
                options,
            )
            .await
    }
}
