use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct PolymarketV2Client {
    pub http_client: HttpClient,
}

impl PolymarketV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// ### Live updates
    ///
    /// Setup changes are sent as the Polymarket funding status on the user topic.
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
    /// * `market_profile` - Exchange to check. Default `normal`.
    /// * `deposit_wallet` - Must be the user's deposit wallet if sent.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn polymarket_activation_status(
        &self,
        request: &PolymarketActivationStatusQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketActivation, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/venue/polymarket/activation",
                None,
                QueryBuilder::new()
                    .serialize("market_profile", request.market_profile.clone())
                    .string("deposit_wallet", request.deposit_wallet.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Sends only the missing approvals. Returns `{"state":"ready","ready":true}` when none are missing.
    ///
    /// ### Live updates
    ///
    /// The funding status shows `setupReady` when the approvals are final.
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
    pub async fn polymarket_activate(
        &self,
        request: &PolymarketActivationRequest,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketWalletBatchReceipt, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/venue/polymarket/activation",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns the URL and `POLY_*` headers for the client to read its CLOB collateral balance.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn polymarket_clob_balance_headers(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketClobHeaders, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/venue/polymarket/clob/balance-allowance-headers",
                None,
                None,
                options,
            )
            .await
    }

    /// Like `/clob/balance-allowance-headers`, for the CLOB `/balance-allowance/update` call.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn polymarket_clob_balance_update_headers(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketClobHeaders, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/venue/polymarket/clob/balance-allowance-update-headers",
                None,
                None,
                options,
            )
            .await
    }

    /// Use after a lost reply or a `RECONCILIATION_REQUIRED` result.
    ///
    /// # Arguments
    ///
    /// * `request_id` - `Idempotency-Key` of the `POST /orders` request
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn polymarket_order_request(
        &self,
        request_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketOrderReceipt, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/venue/polymarket/order-requests/{}", request_id),
                None,
                None,
                options,
            )
            .await
    }

    /// ### Live updates
    ///
    /// A fill moves pUSD, so a funding status push follows it. Read this list again on that push.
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
    pub async fn polymarket_open_orders(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<Vec<PolymarketOpenOrder>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/venue/polymarket/orders",
                None,
                None,
                options,
            )
            .await
    }

    /// Signs and posts one order to the CLOB. Repeat with the same `Idempotency-Key` to get the saved result; the order is never posted twice.
    ///
    /// ### Live updates
    ///
    /// Fills are followed by a funding status push.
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
    pub async fn polymarket_place_order(
        &self,
        request: &PolymarketPlaceOrderRequest,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketOrderReceipt, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/venue/polymarket/orders",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn polymarket_cancel_order(
        &self,
        order_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketCancelResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/venue/polymarket/orders/{}/cancel", order_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Polymarket Data API value. Cached like `/positions`.
    ///
    /// ### Live updates
    ///
    /// Read again on the funding status push.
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
    pub async fn polymarket_portfolio_value(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketPortfolioValue, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/venue/polymarket/portfolio-value",
                None,
                None,
                options,
            )
            .await
    }

    /// Polymarket Data API positions of the deposit wallet. Responses are cached for up to 30 seconds and refreshed after each indexed wallet change.
    ///
    /// ### Live updates
    ///
    /// Read again on the funding status push.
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
    /// * `status` - Default `OPEN`.
    /// * `limit` - 1 to 500. Default 100.
    /// * `cursor` - `pagination.next_cursor` of the previous page
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn polymarket_positions(
        &self,
        request: &PolymarketPositionsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketPositionsPage, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/venue/polymarket/positions",
                None,
                QueryBuilder::new()
                    .serialize("status", request.status.clone())
                    .int("limit", request.limit.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// `v1` needs `marketId`, `indexSet`, and an amount in atomic units. `v2` needs the `conditionId` whose NO shares convert and an amount; only negative-risk (NegRiskModule) conditions convert.
    ///
    /// ### Live updates
    ///
    /// A pUSD change is followed by a funding status push.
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
    pub async fn polymarket_convert_positions(
        &self,
        request: &PolymarketPositionRequest,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketWalletBatchReceipt, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/venue/polymarket/positions/convertPositions",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Needs `conditionId` and an amount of each outcome, in atomic units. For `v2`, the amount `"max"` merges the smaller outcome balance; 400 when it is zero.
    ///
    /// ### Live updates
    ///
    /// The pUSD credit is followed by a funding status push.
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
    pub async fn polymarket_merge_positions(
        &self,
        request: &PolymarketPositionRequest,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketWalletBatchReceipt, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/venue/polymarket/positions/mergePositions",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Needs `conditionId`. Pays out the winning shares in pUSD. For `v2`, the wallet's outcome balances are read at the finalized block; 400 when there is nothing to redeem.
    ///
    /// ### Live updates
    ///
    /// The pUSD credit is followed by a funding status push.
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
    pub async fn polymarket_redeem_positions(
        &self,
        request: &PolymarketPositionRequest,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketWalletBatchReceipt, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/venue/polymarket/positions/redeemPositions",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Needs `conditionId` and a pUSD amount in atomic units, at most the available balance.
    ///
    /// ### Live updates
    ///
    /// The pUSD debit is followed by a funding status push.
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
    pub async fn polymarket_split_position(
        &self,
        request: &PolymarketPositionRequest,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketWalletBatchReceipt, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/venue/polymarket/positions/splitPosition",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Read from indexed Polygon logs, newest first. A fill can show before its block is final.
    ///
    /// ### Live updates
    ///
    /// Each fill is followed by a funding status push. Read the first page again on that push.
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
    /// * `cursor` - `next_cursor` of the previous page
    /// * `limit` - 1 to 100. Default 100.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn polymarket_trades(
        &self,
        request: &PolymarketTradesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketTradesPage, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/venue/polymarket/trades",
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Creates the user's signer account on first use. A recently proven ready wallet is answered without chain reads.
    ///
    /// ### Live updates
    ///
    /// Setup changes are sent as the Polymarket funding status on the user topic.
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
    pub async fn polymarket_wallet(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketWallet, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/venue/polymarket/wallet",
                None,
                None,
                options,
            )
            .await
    }

    /// ### Live updates
    ///
    /// Deployment changes are sent as the Polymarket funding status on the user topic.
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
    /// * `address` - Must be the user's deposit wallet if sent.
    /// * `transaction_id` - Relayer transaction to check
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn polymarket_deploy_status(
        &self,
        request: &PolymarketDeployStatusQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketDeployStatus, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/venue/polymarket/wallet/deposit/deploy",
                None,
                QueryBuilder::new()
                    .string("address", request.address.clone())
                    .string("transaction_id", request.transaction_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Creates the signer account if needed and starts deployment. Safe to repeat.
    ///
    /// ### Live updates
    ///
    /// Deployment changes are sent as the Polymarket funding status on the user topic.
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
    pub async fn polymarket_deploy(
        &self,
        request: &PolymarketDeployRequest,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketDeployStatus, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/venue/polymarket/wallet/deposit/deploy",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// For `phantom`, sign the quoted transaction and send it to `POST /v2/venue/funding/operations/{id}/source-transaction`.
    ///
    /// ### Live updates
    ///
    /// Operation changes are sent as the Polymarket funding status on the user topic.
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
    pub async fn polymarket_funding_quote(
        &self,
        request: &PolymarketFundingQuoteRequest,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketFundingQuote, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/venue/polymarket/wallet/relay/quote",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Same result as `GET /v2/venue/funding/operations/{id}`.
    ///
    /// ### Live updates
    ///
    /// Operation changes are sent as the Polymarket funding status on the user topic.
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
    /// * `operation_id` - Operation ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn polymarket_funding_operation(
        &self,
        request: &PolymarketFundingOperationQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<VenueOperation, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/venue/polymarket/wallet/relay/status",
                None,
                QueryBuilder::new()
                    .string("operationId", request.operation_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// The amount must not exceed the available balance (pUSD minus open buy orders). For other chains, use `/withdrawals/quote`.
    ///
    /// ### Live updates
    ///
    /// The funding status balance changes when the transfer is indexed.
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
    pub async fn polymarket_withdraw(
        &self,
        request: &PolymarketWithdrawRequest,
        options: Option<RequestOptions>,
    ) -> Result<PolymarketWalletBatchReceipt, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/venue/polymarket/withdraw",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn polymarket_withdrawal_options(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<WithdrawalOptions, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/venue/polymarket/withdrawals/options",
                None,
                None,
                options,
            )
            .await
    }

    /// Creates a `quoted` withdrawal operation. No funds move until `/withdrawals/{id}/confirm`.
    ///
    /// ### Live updates
    ///
    /// Operation changes are sent as the Polymarket funding status on the user topic.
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
    pub async fn polymarket_withdrawal_quote(
        &self,
        request: &WithdrawalQuoteRequest,
        options: Option<RequestOptions>,
    ) -> Result<WithdrawalOperation, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/venue/polymarket/withdrawals/quote",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Starts the transfer. A confirmed or finished operation is returned unchanged.
    ///
    /// ### Live updates
    ///
    /// Operation changes are sent as the Polymarket funding status on the user topic.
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
    pub async fn polymarket_withdrawal_confirm(
        &self,
        id: &str,
        request: &Option<WithdrawalConfirmRequest>,
        options: Option<RequestOptions>,
    ) -> Result<WithdrawalOperation, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/venue/polymarket/withdrawals/{}/confirm", id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
