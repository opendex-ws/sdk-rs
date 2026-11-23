use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct VenueFundingV2Client {
    pub http_client: HttpClient,
}

impl VenueFundingV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// ### Live updates
    ///
    /// Funding status changes are sent to the authenticated user's private topic.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `VENUE_FUNDING_STATUS`
    ///
    /// # Arguments
    ///
    /// * `id` - Funding operation ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn venue_funding_operation(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<VenueOperation, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/venue/funding/operations/{}", id),
                None,
                None,
                options,
            )
            .await
    }

    /// The transaction must match the stored quote and its source wallet. The server stores the signed transaction before submission and recovers repeat requests from the saved result.
    ///
    /// ### Live updates
    ///
    /// Funding status changes are sent to the authenticated user's private topic.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `VENUE_FUNDING_STATUS`
    ///
    /// # Arguments
    ///
    /// * `id` - Funding operation ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn venue_funding_submit_source(
        &self,
        id: &str,
        request: &SourceTransactionRequest,
        options: Option<RequestOptions>,
    ) -> Result<SourceTransactionResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/venue/funding/operations/{}/source-transaction", id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// ### Live updates
    ///
    /// Funding status changes are sent to the authenticated user's private topic.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `VENUE_FUNDING_STATUS`
    ///
    /// # Arguments
    ///
    /// * `venue` - Venue to recover
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn venue_funding_recovery(
        &self,
        venue: &FundingVenue,
        options: Option<RequestOptions>,
    ) -> Result<FundingRecovery, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/venue/funding/recovery/{}", venue),
                None,
                None,
                options,
            )
            .await
    }

    /// ### Live updates
    ///
    /// Funding status changes are sent to the authenticated user's private topic.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `VENUE_FUNDING_STATUS`
    ///
    /// # Arguments
    ///
    /// * `venue` - Venue to check
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn venue_funding_machine(
        &self,
        venue: &FundingVenue,
        options: Option<RequestOptions>,
    ) -> Result<FundingMachine, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/venue/funding/state/{}", venue),
                None,
                None,
                options,
            )
            .await
    }

    /// ### Live updates
    ///
    /// Funding status changes are sent to the authenticated user's private topic.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `VENUE_FUNDING_STATUS`
    ///
    /// # Arguments
    ///
    /// * `venue` - Venue to check
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn venue_funding_status(
        &self,
        venue: &FundingVenue,
        options: Option<RequestOptions>,
    ) -> Result<FundingStatus, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/venue/funding/status/{}", venue),
                None,
                None,
                options,
            )
            .await
    }

    /// ### Live updates
    ///
    /// Withdrawal state changes are sent to the authenticated user's private topic.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `VENUE_FUNDING_STATUS`
    ///
    /// # Arguments
    ///
    /// * `id` - Withdrawal operation ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn hyperliquid_withdraw_operation(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Operation, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/venue/hyperliquid/wallet/withdraw/operations/{}", id),
                None,
                None,
                options,
            )
            .await
    }

    /// Persists the immutable withdraw3 destination and amount before the client submits it. The amount is decimal USDC with at most 6 decimals. X-Request-ID is the quote idempotency key. Submit the returned withdraw3 body to POST /v2/venue/hyperliquid/exchange with the returned `operationId` as X-Request-ID.
    ///
    /// ### Live updates
    ///
    /// Withdrawal state changes are sent to the authenticated user's private topic.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `VENUE_FUNDING_STATUS`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn hyperliquid_withdraw_quote(
        &self,
        request: &QuoteRequest,
        options: Option<RequestOptions>,
    ) -> Result<QuoteResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/venue/hyperliquid/wallet/withdraw/relay/quote",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Loads the quote with the authenticated user, validates the owner proof, and submits the stored withdraw3 to Hyperliquid. The call is idempotent by operation ID. Send the encoded owner proof in X-Owner-Proof.
    ///
    /// ### Live updates
    ///
    /// Withdrawal state changes are sent to the authenticated user's private topic.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `VENUE_FUNDING_STATUS`
    ///
    /// # Arguments
    ///
    /// * `id` - Withdrawal operation ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn hyperliquid_withdraw_confirm(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Operation, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/venue/hyperliquid/wallet/withdraw/{}/confirm", id),
                None,
                None,
                options,
            )
            .await
    }
}
