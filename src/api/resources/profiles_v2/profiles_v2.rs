use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct ProfilesV2Client {
    pub http_client: HttpClient,
}

impl ProfilesV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns matching handles with their avatar and verification state. No wallet.
    ///
    /// # Arguments
    ///
    /// * `q` - Case-insensitive substring of the handle.
    /// * `sources` - Platforms to include. Accepts `sources[]=FOMO`, repeated `sources=FOMO`, and CSV `sources=FOMO,KOL`.
    /// * `chain` - Chain to search. Defaults to `SOL`.
    /// * `cursor` - Opaque page selector from a previous response's `nextCursor`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn profiles_search(
        &self,
        request: &ProfilesSearchQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ProfileSearchResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/profiles/search",
                None,
                QueryBuilder::new()
                    .string("q", request.q.clone())
                    .string_array("sources", request.sources.clone())
                    .serialize("chain", request.chain.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Resolves a platform handle to its analytics without exposing the wallet.
    ///
    /// # Arguments
    ///
    /// * `source` - Platform the handle belongs to: `FOMO`, `PUMPFUN` or `KOL`. Case-insensitive.
    /// * `handle` - Handle as shown on the platform. Case-insensitive exact match.
    /// * `time_range` - Window for `stats`. Defaults to `SEVEN_DAY`.
    /// * `chain` - Chain to read. Defaults to `SOL`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn profiles_get(
        &self,
        source: &str,
        handle: &str,
        request: &ProfilesGetQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TraderProfileResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/profiles/{}/{}", source, handle),
                None,
                QueryBuilder::new()
                    .serialize("timeRange", request.time_range.clone())
                    .serialize("chain", request.chain.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Linked wallets on Solana and Robinhood, the tokens they traded in the flow cube, and their largest 24h net buys. Rank is filled only when that token's top-traders snapshot is already in memory. Launched-token count is omitted because Pair.deployer_address is not indexed. Does not read SwapChain.
    ///
    /// # Arguments
    ///
    /// * `source` - FOMO, PUMPFUN, or KOL
    /// * `handle` - Platform handle
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn profiles_card(
        &self,
        source: &str,
        handle: &str,
        options: Option<RequestOptions>,
    ) -> Result<TraderCard, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/profiles/{}/{}/card", source, handle),
                None,
                None,
                options,
            )
            .await
    }

    /// Each thesis the handle posted, checked against their own swaps on that token.
    ///
    /// # Arguments
    ///
    /// * `source` - `FOMO` or `PUMPFUN`. `KOL` has no thesis feed and returns an empty list.
    /// * `handle` - Handle as shown on the platform. Case-insensitive exact match.
    /// * `chain` - Chain to read. Defaults to `SOL`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn profiles_receipts(
        &self,
        source: &str,
        handle: &str,
        request: &ProfilesReceiptsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ProfileReceiptsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/profiles/{}/{}/receipts", source, handle),
                None,
                QueryBuilder::new()
                    .serialize("chain", request.chain.clone())
                    .build(),
                options,
            )
            .await
    }
}
