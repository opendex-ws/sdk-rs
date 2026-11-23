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

    /// Requires a bearer JWT. Requests withdrawal of the authenticated user's cashback on SOL or RH to an authorized wallet. On success, returns a signed coupon for separate on-chain redemption; it does not submit the transfer itself.
    ///
    /// ### Live updates
    ///
    /// Authenticate to automatically subscribe to `user:{userId}`. Authenticated clients may also subscribe to `referral:commissions_summary` and receive `REFERRAL_COMMISSIONS_SUMMARY` events with commission-summary data and live-window metadata. After a new cashback coupon is created and committed, the server may asynchronously publish `REWARDS_CLAIMED_CONFIRMED` on `user:{userId}` with `rewardType: CASHBACK`, chain, signature, coupon hash, amount, deadline, recipient address, token, and recovery ID. Reusing an unexpired active coupon does not emit this event. Use the subscription acknowledgement's `subId` to unsubscribe; subscriptions end when unsubscribed or when the WebSocket connection closes. These notifications are asynchronous and do not replace the HTTP response.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    /// - `referral_commissions_summary` (`referral:commissions_summary`)
    ///
    /// Related messages:
    /// - `REWARDS_CLAIMED_CONFIRMED`
    /// - `REFERRAL_COMMISSIONS_SUMMARY`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn referral_cashback(
        &self,
        request: &WithdrawRequest,
        options: Option<RequestOptions>,
    ) -> Result<V2WithdrawResponse, ApiError> {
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

    /// Requires bearer authentication and returns the authenticated user's current referral code. The code is the user's username when one is set; otherwise, it is a short UUID-based code.
    ///
    /// ### Live updates
    ///
    /// Authenticated WebSocket clients can subscribe to `referral:code` (topic `referral:code`) to receive `REFERRAL_CODE` events. Each event's `data` contains the authenticated user's current referral code; delivery continues until unsubscribed or the connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `referral_code` (`referral:code`)
    ///
    /// Related messages:
    /// - `REFERRAL_CODE`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn referral_get_code(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<ReferralCodeResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/referral/code", None, None, options)
            .await
    }

    /// Returns the authenticated user's referral commission history for the current organization, ordered newest first.
    ///
    /// # Arguments
    ///
    /// * `page` - Zero-based page index. Defaults to 0.
    /// * `limit` - Maximum commissions in the page. Defaults to 20 and is capped at 100.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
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

    /// Returns the authenticated user's referral commission summary across supported chains, including revenue totals, top referrals, fee rates, and withdrawable balances. Send a bearer token in the `Authorization` header; use `totalRevenueUsdStr` for the exact decimal value.
    ///
    /// ### Live updates
    ///
    /// With authenticated credentials, subscribe to `referral:commissions_summary` to receive `REFERRAL_COMMISSIONS_SUMMARY` events on the authenticated `user:{userId}` topic. Each event contains the commission summary in `data` and live-window metadata in `meta`. The subscription remains active until you unsubscribe with the acknowledgement's `subId` or close the connection.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `referral_commissions_summary` (`referral:commissions_summary`)
    ///
    /// Related messages:
    /// - `REFERRAL_COMMISSIONS_SUMMARY`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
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

    /// Returns the authenticated user's system fee rate, affiliate rate, cashback rate, and currently available cashback for the specified chain.
    ///
    /// ### Live updates
    ///
    /// This operation has a related authenticated live stream for commission summaries. Subscribe to `referral:commissions_summary`; messages use the `REFERRAL_COMMISSIONS_SUMMARY` event on the authenticated `user:{userId}` topic. Read the `CommissionSummaryResponse` from `data` and live-window metadata from `meta`. Use the subscription acknowledgement's `subId` to unsubscribe; the stream ends when unsubscribed or when the WebSocket connection closes. This stream is separate from the REST fee-rate response.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `referral_commissions_summary` (`referral:commissions_summary`)
    ///
    /// Related messages:
    /// - `REFERRAL_COMMISSIONS_SUMMARY`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain whose fee rates and cashback to return.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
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

    /// Requires bearer-token authentication. Returns the authenticated user's referrer, including the referrer's user ID, optional username, and wallet addresses by supported chain.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn referral_get_referrer(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<ReferrerResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/referral/referrer", None, None, options)
            .await
    }

    /// Sets or replaces the authenticated user's referrer using a username or short UUID resolved within the user's organization.
    ///
    /// ### Live updates
    ///
    /// Successful updates may produce authenticated WebSocket notifications. The authenticated `referral:code` topic emits `REFERRAL_CODE`; authentication automatically subscribes the client to `user:{userId}`, which receives `REFERRAL_CODE` and `USER_PROFILE` events. Frames carry payloads in `data`, the event name in `event`, and the topic in `topic`. Subscriptions remain active until unsubscribed or the connection closes; unsubscribe using the `subId` from the subscribe acknowledgement.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `referral_code` (`referral:code`)
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `REFERRAL_CODE`
    /// - `USER_PROFILE`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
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

    /// Unauthenticated lookup of a user by username or short UUID. Username matching is case-insensitive. On success, returns the user's ID and username when set; an unmatched code returns 404.
    ///
    /// # Arguments
    ///
    /// * `code` - Username or short UUID to resolve. A short UUID resolves as a user ID, anything else as a case-insensitive username.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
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

    /// Issues a signed coupon for withdrawing affiliate commission to a wallet the caller owns. Redeem the coupon on chain yourself: this endpoint does not submit or confirm any transaction. The amount is in the token's smallest unit and the coupon expires at its deadline.
    ///
    /// ### Live updates
    ///
    /// Authenticated clients can subscribe to `user:{userId}` and `referral:commissions_summary` for related live updates. The user topic requires the authenticated user’s UUID, and events for the commission-summary subscription are emitted on that authenticated user topic. Events may include `REWARDS_CLAIMED_CONFIRMED` and `REFERRAL_COMMISSIONS_SUMMARY`; each frame includes `topic`, `event`, and `data`, while commission-summary frames also include `meta` with `windowId` and `endCursor`. Subscriptions remain active until unsubscribed or the socket closes. These asynchronous events are separate from and do not replace the synchronous HTTP response or confirm on-chain withdrawal finalization.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    /// - `referral_commissions_summary` (`referral:commissions_summary`)
    ///
    /// Related messages:
    /// - `REWARDS_CLAIMED_CONFIRMED`
    /// - `REFERRAL_COMMISSIONS_SUMMARY`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn referral_withdraw(
        &self,
        request: &WithdrawRequest,
        options: Option<RequestOptions>,
    ) -> Result<V2WithdrawResponse, ApiError> {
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

    pub async fn referral_withdrawal_summary(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<AffiliateWithdrawalSummaryResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/referral/withdrawal-summary",
                None,
                None,
                options,
            )
            .await
    }

    pub async fn referral_create_withdrawal(
        &self,
        idempotency_key: &str,
        request: &Option<AffiliateWithdrawalRequest>,
        options: Option<RequestOptions>,
    ) -> Result<AffiliateWithdrawalResponse, ApiError> {
        let mut options = options.unwrap_or_default();
        options
            .additional_headers
            .insert("Idempotency-Key".to_string(), idempotency_key.to_string());
        self.http_client
            .execute_request(
                Method::POST,
                "v2/referral/withdrawals",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                Some(options),
            )
            .await
    }

    pub async fn referral_get_withdrawal(
        &self,
        idempotency_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<AffiliateWithdrawalResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/referral/withdrawals/{}", idempotency_key),
                None,
                None,
                options,
            )
            .await
    }
}
