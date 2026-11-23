use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct WalletsV2Client {
    pub http_client: HttpClient,
}

impl WalletsV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns recent swaps by labeled wallets, newest first. Use it to populate a
    /// list before following `wallets:feed` for live swaps.
    ///
    /// ### Live updates
    ///
    /// Use this once to populate the list, then follow `wallets:feed` for live swaps.
    ///
    /// WebSocket relation: `primary`.
    ///
    /// Related topics:
    /// - `wallets_feed` (`wallets:feed`)
    ///
    /// Related messages:
    /// - `LABELED_WALLET_SWAP`
    ///
    /// # Arguments
    ///
    /// * `labels` - Labels to include. Accepts `labels[]=name`, repeated `labels=name`, and CSV `labels=name,other`.
    /// * `sources` - Platforms to include. Accepts `sources[]=FOMO`, repeated `sources=FOMO`, and CSV `sources=FOMO,KOL`.
    /// * `wallets` - Restrict to these wallets. Accepts `wallets[]=address`, repeated `wallets=address`, and CSV `wallets=address,other`.
    /// * `curated` - Only swaps from wallets you curated. Requires authentication.
    ///
    /// REST only. The socket has no `curated` param: subscribe to
    /// `wallets:personal` instead, which is the curated stream.
    /// * `chain` - Chain to read. Defaults to `SOL`.
    /// * `unlabeled_fomo_chains` - Chains whose FOMO-program swaps are included even when the wallet has
    /// no label. Accepts `unlabeledFomoChains[]=RH`, a repeated param, and CSV.
    /// Omit for the labeled feed only.
    /// * `minutes` - How far back to look, in minutes. Defaults to 10, which is also the cap.
    /// * `min_usd` - Inclusive floor on swap size in USD. Defaults to 10.
    /// * `max_usd` - Inclusive ceiling on swap size in USD. Must not be below `minUsd`.
    /// * `side` - `BUY` or `SELL`. Omit for both.
    /// * `limit` - Maximum rows to return. Capped at 500.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn wallets_feed(
        &self,
        request: &WalletsFeedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<LabeledWalletFeedResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/wallets/feed",
                None,
                QueryBuilder::new()
                    .string_array("labels", request.labels.clone())
                    .string_array("sources", request.sources.clone())
                    .string_array("wallets", request.wallets.clone())
                    .bool("curated", request.curated.clone())
                    .serialize("chain", request.chain.clone())
                    .string_array("unlabeledFomoChains", request.unlabeled_fomo_chains.clone())
                    .int("minutes", request.minutes.clone())
                    .float("minUsd", request.min_usd.clone())
                    .float("maxUsd", request.max_usd.clone())
                    .string("side", request.side.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Pre-aggregated labeled FOMO and Pump wallets on Solana and Robinhood. Does not read SwapChain. `window=15m` is the short cluster. `window=24h` is the day board. A stale cube is returned as-is.
    ///
    /// # Arguments
    ///
    /// * `window` - `24h` (default) or `15m`.
    /// * `chain` - `SOL`, `RH`, or omitted for both.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn wallets_flows(
        &self,
        request: &WalletsFlowsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<FlowBoard, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/wallets/flows",
                None,
                QueryBuilder::new()
                    .string("window", request.window.clone())
                    .string("chain", request.chain.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns every wallet that carries a label, with whether you curated it.
    ///
    /// ### Live updates
    ///
    /// Swaps by these wallets stream on `wallets:feed`.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `wallets_feed` (`wallets:feed`)
    ///
    /// Related messages:
    /// - `LABELED_WALLET_SWAP`
    ///
    /// # Arguments
    ///
    /// * `query` - Case-insensitive search over label text and wallet address.
    /// * `sources` - Platforms to include. Accepts `sources[]=FOMO`, repeated `sources=FOMO`, and CSV `sources=FOMO,KOL`.
    /// * `chain` - Chain to list. Defaults to `SOL`.
    /// * `cursor` - Opaque page selector from a previous response's `nextCursor` or
    /// `prevCursor`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn wallets_labeled(
        &self,
        request: &WalletsLabeledQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<LabeledWalletsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/wallets/labeled",
                None,
                QueryBuilder::new()
                    .structured_query("query", request.query.clone())
                    .string_array("sources", request.sources.clone())
                    .serialize("chain", request.chain.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the distinct wallet labels and how many wallets carry each one.
    ///
    /// # Arguments
    ///
    /// * `query` - Case-insensitive search over label text and wallet address.
    /// * `sources` - Platforms to include. Accepts `sources[]=FOMO`, repeated `sources=FOMO`, and CSV `sources=FOMO,KOL`.
    /// * `chain` - Chain to list. Defaults to `SOL`.
    /// * `cursor` - Opaque page selector from a previous response's `nextCursor` or
    /// `prevCursor`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn wallets_labels(
        &self,
        request: &WalletsLabelsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WalletLabelsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/wallets/labels",
                None,
                QueryBuilder::new()
                    .structured_query("query", request.query.clone())
                    .string_array("sources", request.sources.clone())
                    .serialize("chain", request.chain.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the wallets you curated for the `wallets:personal` topic.
    ///
    /// ### Live updates
    ///
    /// Swaps by curated wallets arrive on `wallets:personal`.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `wallets_personal` (`wallets:personal`)
    ///
    /// Related messages:
    /// - `LABELED_WALLET_SWAP`
    ///
    /// # Arguments
    ///
    /// * `query` - Case-insensitive search over label text and wallet address.
    /// * `sources` - Platforms to include. Accepts `sources[]=FOMO`, repeated `sources=FOMO`, and CSV `sources=FOMO,KOL`.
    /// * `chain` - Chain to list. Defaults to `SOL`.
    /// * `cursor` - Opaque page selector from a previous response's `nextCursor` or
    /// `prevCursor`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn wallets_subscriptions(
        &self,
        request: &WalletsSubscriptionsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<LabeledWalletSubscriptionsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/wallets/subscriptions",
                None,
                QueryBuilder::new()
                    .structured_query("query", request.query.clone())
                    .string_array("sources", request.sources.clone())
                    .serialize("chain", request.chain.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Adds a wallet to your curated set. Idempotent.
    ///
    /// ### Live updates
    ///
    /// Takes effect on `wallets:personal` immediately.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `wallets_personal` (`wallets:personal`)
    ///
    /// Related messages:
    /// - `LABELED_WALLET_SWAP`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the wallet trades on
    /// * `wallet` - Wallet address from `/v2/wallets/labeled`
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn wallets_subscribe(
        &self,
        chain: &Chain,
        wallet: &str,
        options: Option<RequestOptions>,
    ) -> Result<LabeledWalletSubscriptionResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/wallets/subscriptions/{}/{}", chain, wallet),
                None,
                None,
                options,
            )
            .await
    }

    /// Removes a wallet from your curated set. Idempotent.
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the wallet trades on
    /// * `wallet` - Wallet address
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
    pub async fn wallets_unsubscribe(
        &self,
        chain: &Chain,
        wallet: &str,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/wallets/subscriptions/{}/{}", chain, wallet),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns posts wallets made about a token, newest first.
    ///
    /// ### Live updates
    ///
    /// Use this once to populate the list, then follow `wallets:thesis` for live posts.
    ///
    /// WebSocket relation: `primary`.
    ///
    /// Related topics:
    /// - `wallets_thesis` (`wallets:thesis`)
    ///
    /// Related messages:
    /// - `THESIS`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain to read. Defaults to `SOL`.
    /// * `token_address` - Only theses about this token. Requires `chain`.
    /// * `curated` - Only theses from wallets you curated. Requires authentication.
    /// * `labels` - Labels to include. Accepts bracketed, repeated, and CSV values. A thesis matches when its author
    /// carries any of them. Omit for every label.
    /// * `sources` - Sources to include. Accepts bracketed, repeated, and CSV values. Omit for every
    /// source. `source` is accepted as an alias.
    /// * `min_marketcap_usd` - Inclusive floor on market cap in USD at post time.
    /// * `before` - Only theses posted before this Unix epoch second.
    /// * `after` - Only theses posted after this Unix epoch second.
    /// * `cursor` - Opaque page selector from a previous response.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn wallets_thesis(
        &self,
        request: &WalletsThesisQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ThesisResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/wallets/thesis",
                None,
                QueryBuilder::new()
                    .serialize("chain", request.chain.clone())
                    .string("tokenAddress", request.token_address.clone())
                    .bool("curated", request.curated.clone())
                    .string_array("labels", request.labels.clone())
                    .string_array("sources", request.sources.clone())
                    .float("minMarketcapUsd", request.min_marketcap_usd.clone())
                    .int("before", request.before.clone())
                    .int("after", request.after.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }
}
