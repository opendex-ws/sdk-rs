use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct TraderAnalyticsV2Client {
    pub http_client: HttpClient,
}

impl TraderAnalyticsV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Public leaderboard of traders for a chain and time range, ordered by the selected period’s PnL in USD, highest first (wallet address breaks ties). Optional filters narrow it by PnL, win rate, trade counts, how recently the trader last swapped, and labeled-wallet platforms (`FOMO`, `PUMPFUN`, `KOL`).
    ///
    /// ### Live updates
    ///
    /// The public trader ranking is available as a live WebSocket stream on topic `traders:ranking`; authentication is not required. Subscribe with the required `chain` and `timeRange` values and any supported cursor, PnL, win-rate, buy-count, sell-count, latest-swap-age, or `sources` filters. Omitted or `null` filters are not applied to the live window. The server sends `TRADER_RANKING` frames containing ranking data and live-window metadata. The subscription remains active until you unsubscribe or close the WebSocket; use the subscription acknowledgement's `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trader_ranking` (`traders:ranking`)
    ///
    /// Related messages:
    /// - `TRADER_RANKING`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain to rank traders on.
    /// * `time_range` - Window the ranking is measured over.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 30 traders and the size cannot be changed.
    /// * `pnl_usd_min` - Inclusive minimum profit or loss in USD. Omit it for no minimum.
    /// * `pnl_usd_max` - Inclusive maximum profit or loss in USD. Omit it for no maximum.
    /// * `win_rate_pct_min` - Inclusive minimum win rate. Omit it for no minimum.
    /// * `win_rate_pct_max` - Inclusive maximum win rate. Omit it for no maximum.
    /// * `buy_count_min` - Inclusive minimum number of buys. Omit it for no minimum.
    /// * `buy_count_max` - Inclusive maximum number of buys. Omit it for no maximum.
    /// * `sell_count_min` - Inclusive minimum number of sells. Omit it for no minimum.
    /// * `sell_count_max` - Inclusive maximum number of sells. Omit it for no maximum.
    /// * `latest_swap_age_minutes_min` - Inclusive minimum whole minutes since the trader's last swap. Omit it for no minimum.
    /// * `latest_swap_age_minutes_max` - Inclusive maximum whole minutes since the trader's last swap. Omit it for no maximum.
    /// * `sources` - Platforms to include (`FOMO`, `PUMPFUN`, `KOL`), comma separated. Omit it or leave it empty for the global ranking. Labeled-wallet identity is returned on every ranking row, not only when this filter is set.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn traders_ranking(
        &self,
        request: &TradersRankingQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TraderRankingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/traders/ranking",
                None,
                QueryBuilder::new()
                    .serialize("chain", Some(request.chain.clone()))
                    .serialize("timeRange", Some(request.time_range.clone()))
                    .string("cursor", request.cursor.clone())
                    .float("pnlUsdMin", request.pnl_usd_min.clone())
                    .float("pnlUsdMax", request.pnl_usd_max.clone())
                    .float("winRatePctMin", request.win_rate_pct_min.clone())
                    .float("winRatePctMax", request.win_rate_pct_max.clone())
                    .int("buyCountMin", request.buy_count_min.clone())
                    .int("buyCountMax", request.buy_count_max.clone())
                    .int("sellCountMin", request.sell_count_min.clone())
                    .int("sellCountMax", request.sell_count_max.clone())
                    .int(
                        "latestSwapAgeMinutesMin",
                        request.latest_swap_age_minutes_min.clone(),
                    )
                    .int(
                        "latestSwapAgeMinutesMax",
                        request.latest_swap_age_minutes_max.clone(),
                    )
                    .string_array("sources", request.sources.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Finds traders whose wallet address starts with the query, or whose label contains it. Returns the same ranking rows as the leaderboard, so the stats reflect the requested `timeRange`.
    ///
    /// # Arguments
    ///
    /// * `chain` - Only search wallets on this chain. Omit it to search every chain.
    /// * `time_range` - Window the returned stats are measured over.
    /// * `q` - Text to search for, matched as a wallet-address prefix or a
    /// case-insensitive substring of the wallet label.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn traders_search(
        &self,
        request: &TradersSearchQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TraderRankingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/traders/search",
                None,
                QueryBuilder::new()
                    .serialize("chain", request.chain.clone())
                    .serialize("timeRange", Some(request.time_range.clone()))
                    .string("q", request.q.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns public trading analytics for the specified wallet and chain for the selected `timeRange`. No authentication is required; a not-found error is returned when no trading data exists for the requested period. The required `timeRange` query parameter selects the analytics period.
    ///
    /// ### Live updates
    ///
    /// Subscribe to `traders:{chain}:{wallet}:overview` with the chain, wallet, and required `timeRange` parameters to receive `TRADER_OVERVIEW` frames on `traders:{chain}:{wallet}:overview`. Each frame contains the updated overview in `data`. Updates continue until unsubscribed or the WebSocket connection closes; unsubscribe using the subscription acknowledgement's `subId`.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trader_overview` (`traders:{chain}:{wallet}:overview`)
    ///
    /// Related messages:
    /// - `TRADER_OVERVIEW`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the wallet is on.
    /// * `wallet_address` - Address of the wallet.
    /// * `time_range` - Window the analytics are measured over.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn traders_overview(
        &self,
        chain: &Chain,
        wallet_address: &Address,
        request: &TradersOverviewQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TraderOverview, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/traders/{}/{}", chain, wallet_address.0),
                None,
                QueryBuilder::new()
                    .serialize("timeRange", Some(request.time_range.clone()))
                    .build(),
                options,
            )
            .await
    }

    /// Traces where a wallet's funds came from, listing each funding transfer with what is known about the sender. Solana only. History reaches back as far as `summary.coverageStart`.
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the wallet is on
    /// * `wallet_address` - Address of the wallet
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `limit` - Maximum funding events in the page, from 1 through 100. Defaults to 25; 0 and values above 100 are rejected with 400.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trader_wallet_funding(
        &self,
        chain: &Chain,
        wallet_address: &str,
        request: &TraderWalletFundingQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WalletFundingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/traders/{}/{}/funding", chain, wallet_address),
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the selected wallet’s swap history on `SOL` and `RH`, ordered newest first in pages of up to 20 records.
    ///
    /// ### Live updates
    ///
    /// Live swap-history updates are published on the v2 WebSocket topic `traders:{chain}:{wallet}:swaps`. Subscribe with the request’s `chain` and `walletAddress` values and optionally provide an `endCursor` as the subscription’s `from` value. Frames use event `TRADER_SWAPS` and contain a `TraderTokenSwapsResponse` in `data`; the subscription remains active until unsubscribed or the connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trader_swaps` (`traders:{chain}:{wallet}:swaps`)
    ///
    /// Related messages:
    /// - `TRADER_SWAPS`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the wallet is on.
    /// * `wallet_address` - Address of the wallet.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 20 swaps.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn traders_swaps(
        &self,
        chain: &Chain,
        wallet_address: &Address,
        request: &TradersSwapsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TraderTokenSwapsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/traders/{}/{}/swaps", chain, wallet_address.0),
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns up to 20 per-token PnL summaries for the wallet and required reporting window. Optionally filter results by `ACTIVE` or `PAUSED` status, and use the returned `nextCursor` as `cursor` to retrieve the next page.
    ///
    /// ### Live updates
    ///
    /// Subscribe to `traders:{chain}:{wallet}:tokens` with required `timeRange` and optional `endCursor` and `status`. The stream sends `TRADER_TOKEN_PNL` frames containing a complete token-PnL response in `data` until you unsubscribe or the WebSocket connection closes; use the subscription acknowledgment’s `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trader_token_pnl` (`traders:{chain}:{wallet}:tokens`)
    ///
    /// Related messages:
    /// - `TRADER_TOKEN_PNL`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the wallet is on.
    /// * `wallet_address` - Address of the wallet.
    /// * `time_range` - Window the PnL is measured over, aligned to the hour and including the current partial hour.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 20 tokens.
    /// * `status` - Only return positions with this status, where `ACTIVE` means at least 1% of the bought amount is left. Omit it to include both.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn traders_tokens(
        &self,
        chain: &Chain,
        wallet_address: &Address,
        request: &TradersTokensQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TraderTokenPnlResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/traders/{}/{}/tokens", chain, wallet_address.0),
                None,
                QueryBuilder::new()
                    .serialize("timeRange", Some(request.time_range.clone()))
                    .string("cursor", request.cursor.clone())
                    .serialize("status", request.status.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the specified trader’s profit and loss for the specified token over the required period (`ONE_HOUR`, `ONE_DAY`, or `NINETY_DAY`). No authentication is required.
    ///
    /// ### Live updates
    ///
    /// Subscribe to `traders:{chain}:{wallet}:tokens:{token}:pnl` with the required `timeRange` (`ONE_HOUR`, `ONE_DAY`, or `NINETY_DAY`) to receive `TRADER_TOKEN_PNL_DETAIL` events containing the trader-token PnL response. The stream continues until you unsubscribe or the WebSocket connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trader_token_pnl_detail` (`traders:{chain}:{wallet}:tokens:{token}:pnl`)
    ///
    /// Related messages:
    /// - `TRADER_TOKEN_PNL_DETAIL`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the wallet is on.
    /// * `wallet_address` - Address of the wallet.
    /// * `token_address` - Address of the token to report PnL for.
    /// * `time_range` - Window the PnL is measured over.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn traders_token_pnl(
        &self,
        chain: &Chain,
        wallet_address: &Address,
        token_address: &Address,
        request: &TradersTokenPnlQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TraderTokenPnlDetailResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "v2/traders/{}/{}/tokens/{}/pnl",
                    chain, wallet_address.0, token_address.0
                ),
                None,
                QueryBuilder::new()
                    .serialize("timeRange", Some(request.time_range.clone()))
                    .build(),
                options,
            )
            .await
    }

    /// Lists up to 20 newest-first swaps for the specified wallet, token, and chain. This public analytics endpoint requires no authentication; omit `cursor` for the initial page and pass a returned `nextCursor` or `prevCursor` unchanged to navigate.
    ///
    /// ### Live updates
    ///
    /// A related WebSocket subscription to `traders:{chain}:{wallet}:tokens:{token}:swaps` streams `TRADER_TOKEN_SWAPS` data frames containing swap responses for the specified chain, wallet, and token until unsubscribed or the connection closes. An optional cursor may select the initial window.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trader_token_swaps` (`traders:{chain}:{wallet}:tokens:{token}:swaps`)
    ///
    /// Related messages:
    /// - `TRADER_TOKEN_SWAPS`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the wallet is on.
    /// * `wallet_address` - Address of the wallet.
    /// * `token_address` - Only return swaps on this token.
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 20 swaps.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn traders_token_swaps(
        &self,
        chain: &Chain,
        wallet_address: &Address,
        token_address: &Address,
        request: &TradersTokenSwapsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TraderTokenSwapsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "v2/traders/{}/{}/tokens/{}/swaps",
                    chain, wallet_address.0, token_address.0
                ),
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Lists transfers into and out of a wallet, each classified by what the surrounding transaction was doing. Solana only. History reaches back `retentionDays`.
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the wallet is on
    /// * `wallet_address` - Address of the wallet
    /// * `cursor` - Cursor from a previous page. Omit it for the first page.
    /// * `limit` - Maximum transfers in the page, from 1 through 100. Defaults to 25; 0 and values above 100 are rejected with 400.
    /// * `direction` - Only return transfers in this direction: `incoming`, `outgoing`, or `self` (`selfTransfer` is accepted as an alias). Responses always emit the direction as `selfTransfer`. Omit it to include every direction.
    /// * `class` - Only return transfers of this class, such as `direct_transfer` or
    /// `swap_leg`. Omit it to include every class.
    /// * `asset` - Only return transfers of this asset kind: `sol` or `token`. Omit it to
    /// include both.
    /// * `mint` - Only return transfers of the token with this mint. Omit it to include
    /// every token.
    /// * `from` - Inclusive lower event-time bound as an ISO 8601 timestamp.
    /// * `to` - Exclusive upper event-time bound as an ISO 8601 timestamp.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn trader_wallet_transfers(
        &self,
        chain: &Chain,
        wallet_address: &str,
        request: &TraderWalletTransfersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WalletTransferHistoryResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/traders/{}/{}/transfers", chain, wallet_address),
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .int("limit", request.limit.clone())
                    .string("direction", request.direction.clone())
                    .string("class", request.class.clone())
                    .string("asset", request.asset.clone())
                    .string("mint", request.mint.clone())
                    .string("from", request.from.clone())
                    .string("to", request.to.clone())
                    .build(),
                options,
            )
            .await
    }
}
