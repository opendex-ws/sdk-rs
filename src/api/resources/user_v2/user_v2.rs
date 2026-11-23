use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct UserV2Client {
    pub http_client: HttpClient,
}

impl UserV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns up to 50 tokens favourited by the authenticated user, with opaque cursor pagination.
    ///
    /// ### Live updates
    ///
    /// Subscribe as an authenticated user to `user:favourites` to receive an initial `USER_FAVOURITES` snapshot and refreshed snapshots when favourites are added or removed. You may optionally provide live cursor `endCursor` or `startCursor` parameters. The subscription lasts until you unsubscribe or the connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user_favourites` (`user:favourites`)
    ///
    /// Related messages:
    /// - `USER_FAVOURITES`
    ///
    /// # Arguments
    ///
    /// * `cursor` - Cursor from a previous page. Omit it for the first page. Each page holds 50 favourites.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_get_favourites(
        &self,
        request: &UserGetFavouritesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<UserFavouritesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/user/favourites",
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Requires authentication. Adds the specified token to the authenticated user's favourites. Provide its contract address and chain. Returns 204 No Content on success.
    ///
    /// ### Live updates
    ///
    /// Authenticated clients can subscribe to the user:favourites topic to receive USER_FAVOURITES events containing the current favourites response. A newly added favourite may trigger an update; the stream remains active until unsubscribed or the WebSocket connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user_favourites` (`user:favourites`)
    ///
    /// Related messages:
    /// - `USER_FAVOURITES`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
    pub async fn user_add_favourite(
        &self,
        request: &AddFavouriteRequest,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/user/favourites",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Requires bearer authentication. Removes the authenticated user's favourite for the specified token and chain. Returns no response body on success.
    ///
    /// ### Live updates
    ///
    /// After a successful removal, authenticated subscribers to `user:favourites` may receive a `USER_FAVOURITES` event containing the user's refreshed favourites list. Unsubscribe when these updates are no longer needed.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user_favourites` (`user:favourites`)
    ///
    /// Related messages:
    /// - `USER_FAVOURITES`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `token_address` - Address of the token to remove from favourites.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
    pub async fn user_remove_favourite(
        &self,
        chain: &Chain,
        token_address: &str,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/user/favourites/{}/{}", chain, token_address),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns a paginated list of profiles that follow the authenticated user. Send a bearer token to authenticate; `page` is zero-based, and `hasMore` indicates whether another page is available.
    ///
    /// # Arguments
    ///
    /// * `page` - Zero-based page index. Defaults to 0.
    /// * `limit` - Maximum profiles in the page. Defaults to 20 and is capped at 100.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_get_followers(
        &self,
        request: &UserGetFollowersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedProfileResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/user/followers",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns a paginated list of profiles followed by the authenticated user.
    ///
    /// # Arguments
    ///
    /// * `page` - Zero-based page index. Defaults to 0.
    /// * `limit` - Maximum profiles in the page. Defaults to 20 and is capped at 100.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_get_following(
        &self,
        request: &UserGetFollowingQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedProfileResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/user/following",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// ### Live updates
    ///
    /// REST and USER_PNL return the same private full-state P&L data for the selected range.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user_pnl` (`USER_PNL`)
    ///
    /// Related messages:
    /// - `USER_PNL`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_get_pnl(
        &self,
        request: &UserGetPnlQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<UserPnlResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/user/pnl",
                None,
                QueryBuilder::new()
                    .serialize("range", Some(request.range.clone()))
                    .build(),
                options,
            )
            .await
    }

    /// Returns the authenticated user's profile state, social counts, and trading performance statistics.
    ///
    /// ### Live updates
    ///
    /// Authenticated WebSocket subscriptions provide live updates related to this profile. Subscribe to `user:profile` for `USER_PROFILE` events with a `ProfileResponse` in `data`, or to `trades:completed` for `USER_TRADES` events with live completed-trade data. The `trades:completed` subscription accepts optional `from` cursor-window parameters. Each subscription remains active until you unsubscribe using the subscription acknowledgement's `subId` or the WebSocket connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trades_completed` (`trades:completed`)
    /// - `user_profile` (`user:profile`)
    ///
    /// Related messages:
    /// - `USER_TRADES`
    /// - `USER_PROFILE`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_get_profile(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<ProfileResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/user/profile", None, None, options)
            .await
    }

    /// Uploads or replaces the caller's profile picture. Send `imageData` as base64 JPEG, PNG, WebP, or GIF, optionally with a `data:image/...;base64,` prefix. The decoded image must be no larger than 5 MiB and 256x256. Returns the stored key.
    ///
    /// ### Live updates
    ///
    /// After a successful upload, an authenticated client subscribed to the `user:profile` topic can receive a `USER_PROFILE` event on its `user:{userId}` topic. The event data is the updated `ProfileResponse`; the subscription remains active until unsubscribed or the WebSocket connection closes. Event delivery is not guaranteed by the HTTP success response.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user_profile` (`user:profile`)
    ///
    /// Related messages:
    /// - `USER_PROFILE`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_upload_profile_picture(
        &self,
        request: &ProfilePictureRequest,
        options: Option<RequestOptions>,
    ) -> Result<ProfilePictureResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/user/profile-picture",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Requires bearer authentication and searches active, non-anonymous user profiles within the authenticated organization. Omit `query` or send an empty string to return up to 10 profiles ranked by total wagered amount in USD; a non-empty value returns up to 50 matching profiles.
    ///
    /// # Arguments
    ///
    /// * `query` - Username substring to search for, where `%` and `_` act as wildcards. Omit it to list the top profiles by amount wagered instead.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_search(
        &self,
        request: &UserSearchQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vec<ProfileResponse>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/user/search",
                None,
                QueryBuilder::new()
                    .structured_query("query", request.query.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the authenticated user's public settings, including fee display, fiat-currency display, and anonymous-profile preferences, along with creation and last-update timestamps. Requires a bearer token.
    ///
    /// ### Live updates
    ///
    /// Authenticated live updates are available on the user:settings topic. Subscribe to receive USER_SETTINGS events whose data field is a SettingsResponse snapshot. The emitted topic is scoped as user:{userId}; the stream continues until you unsubscribe or the WebSocket connection closes, and the subscription requires authentication.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user_settings` (`user:settings`)
    ///
    /// Related messages:
    /// - `USER_SETTINGS`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_get_settings(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<SettingsResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/user/settings", None, None, options)
            .await
    }

    /// Requires bearer authentication. Updates the authenticated user's settings from the `settings` object and returns the saved settings.
    ///
    /// ### Live updates
    ///
    /// Authenticated clients subscribed to `user:settings` may receive successful settings changes as `USER_SETTINGS` broadcasts on their `user:{userId}` topic. Each frame contains `topic`, `event`, `data`, and `meta`; `event` is `USER_SETTINGS` and `data` is a `SettingsResponse`. The subscription remains active until the client unsubscribes or closes the connection; use the acknowledgement's `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user_settings` (`user:settings`)
    ///
    /// Related messages:
    /// - `USER_SETTINGS`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_update_settings(
        &self,
        request: &UpdateUserSettingsRequest,
        options: Option<RequestOptions>,
    ) -> Result<SettingsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                "v2/user/settings",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Requires bearer authentication. Returns a snapshot of your aggregated trade statistics grouped by chain (`SOL` and `RH`) and up to 50 of your most recent confirmed swaps.
    ///
    /// ### Live updates
    ///
    /// This REST endpoint does not stream `UserStats`. To receive live completed-trade data, subscribe to the authenticated `trades:completed` topic (`trades:completed:{userId}`), which sends `USER_TRADES` messages containing completed-trade data and live-window metadata. The subscription remains active until you unsubscribe or close the WebSocket connection; use the subscription acknowledgment's `subId` to unsubscribe.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trades_completed` (`trades:completed`)
    ///
    /// Related messages:
    /// - `USER_TRADES`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_get_stats(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<UserStats, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/user/stats", None, None, options)
            .await
    }

    /// Returns paginated failed transaction errors for the authenticated user and organization, optionally filtered by an owned auto-buy or copy-trade bot.
    ///
    /// ### Live updates
    ///
    /// After authenticated subscription to the user:{userId} topic, streams USER_TRADE_UPDATE_ERROR events scoped to the authenticated user and organization until unsubscribed or the WebSocket connection closes. Unsubscribe with the `subId` returned in the subscription acknowledgment.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `USER_TRADE_UPDATE_ERROR`
    ///
    /// # Arguments
    ///
    /// * `page` - Zero-based page index. Defaults to 0.
    /// * `limit` - Maximum errors in the page. Defaults to 20 and is capped at 100.
    /// * `bot_id` - Accepted but ignored. It does not narrow the results.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_get_transaction_errors(
        &self,
        request: &UserGetTransactionErrorsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedTransactionErrorResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/user/transaction-errors",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .string("botId", request.bot_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Requires bearer authentication. Sets the authenticated user's username once. The username must be 4–32 ASCII characters with no whitespace.
    ///
    /// ### Live updates
    ///
    /// After the username is committed, an authenticated client subscribed to `user:profile` may receive a `USER_PROFILE` event on the `user:{userId}` topic. The event's `data` contains the updated `ProfileResponse`. Publication or delivery is not required for the HTTP request to succeed, and the subscription remains active until unsubscribed or the WebSocket closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user_profile` (`user:profile`)
    ///
    /// Related messages:
    /// - `USER_PROFILE`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
    pub async fn user_set_username(
        &self,
        request: &SetUsernameRequest,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/user/username",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Requires a Bearer JWT. Returns the authenticated user's application-managed wallets grouped by supported chain (`SOL` and `RH`), connected wallets, and the combined USD value of all returned assets.
    ///
    /// ### Live updates
    ///
    /// After authenticating the WebSocket connection, subscribe to the private `user:{userId}` topic to receive `USER_BALANCE`, `USER_DEPOSIT`, and `USER_WITHDRAW` events containing updated wallet and transfer data in `data`. Use the subscription acknowledgement's `subId` to unsubscribe. The subscription remains active until you unsubscribe or close the connection.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    ///
    /// Related messages:
    /// - `USER_BALANCE`
    /// - `USER_DEPOSIT`
    /// - `USER_WITHDRAW`
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_get_wallets(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<UserWalletsResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/user/wallets", None, None, options)
            .await
    }

    /// Validates an unsigned transaction for the authenticated user's managed wallet, rejects contracts or Solana programs that are not on the organization's allowlist, signs the managed-wallet slot, broadcasts the transaction, and returns its network signature and submission status.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn call_managed_wallet_contract(
        &self,
        request: &ContractCallRequest,
        options: Option<RequestOptions>,
    ) -> Result<ContractCallResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/user/wallets/contract-call",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Moves the exact signed amount from the user's Solana managed wallet in one call. The organization signs UTF-8 lines joined by `\n`, with no trailing newline: `waas-org-signature-v2`, `org <org_id>`, `user <user_id>`, `wallet <wallet>`, `chain solana`, `to <to>`, `mint <mint>`, `amount <amount>`, optional `max_fee_usdc <value>` when `maxFeeUsdc` is present, `id <id>`, and `ts <ts>`. The signature expires when `ts + 120 < now` or `ts > now + 30`. `maxFeeUsdc` is the maximum sponsor fee in atomic USDC units and is part of the signed text when present. `dryRun` builds the transfer without signing, sending, or reserving `id`. A successful `id` is single use per organization and transfer content; retry the same transfer with the same `id` to receive its stored result, and use a new `id` for another transfer. `REQUEST_FAILED` means the transaction cannot land on chain any more, so a new `id` is safe. A success answer with `status` `pending` means the outcome is not known yet: check the returned `signature` on chain before you send the same transfer under a new `id`.
    ///
    /// Errors: HTTP 403 returns `ORG_SIGNATURE_INVALID`, `ORG_SIGNATURE_KEY_UNKNOWN`, `ORG_SIGNATURE_EXPIRED`, `ORG_SIGNATURE_INTENT_MISMATCH`, or `ORG_PAUSED`; HTTP 409 returns `REQUEST_ID_REUSED`, `REQUEST_IN_PROGRESS`, or `REQUEST_FAILED`; HTTP 422 returns `FEE_ABOVE_MAXIMUM`; HTTP 503 returns `SIGNER_NOT_READY`.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn managed_transfer(
        &self,
        request: &ManagedTransferRequest,
        options: Option<RequestOptions>,
    ) -> Result<ManagedTransferResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/user/wallets/managed-transfer",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Requires Bearer authentication. Validates a native or token withdrawal on SOL or RH and returns a prepared transaction. The transaction is not broadcast, and the wallet balance is unchanged. New integrations use POST /v2/user/wallets/managed-transfer (one call, org signature v2).
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn prepare_wallet_withdrawal(
        &self,
        request: &WalletWithdrawRequest,
        options: Option<RequestOptions>,
    ) -> Result<WalletWithdrawResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/user/wallets/withdraw",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Validates, signs when required, and broadcasts a prepared withdrawal on SOL or RH. Inspect `status` because a successful submission can still be `pending`. New integrations use POST /v2/user/wallets/managed-transfer (one call, org signature v2).
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn confirm_wallet_withdrawal(
        &self,
        request: &WalletWithdrawConfirmRequest,
        options: Option<RequestOptions>,
    ) -> Result<WalletWithdrawConfirmResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/user/wallets/withdraw/confirm",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Sells the requested percentage of the token’s current on-chain balance from the authenticated user’s managed wallet and waits for on-chain confirmation.
    ///
    /// ### Live updates
    ///
    /// An authenticated WebSocket subscription can provide related trade updates on the user’s topic and active or completed trade topics, including `USER_TRADE_UPDATE`, `USER_TRADE_UPDATE_ERROR`, and `USER_TRADES`. Updates continue until you unsubscribe or close the connection; unsubscribe with the ID returned in the subscription acknowledgment.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user` (`user:{userId}`)
    /// - `trades_active` (`trades:active`)
    /// - `trades_completed` (`trades:completed`)
    ///
    /// Related messages:
    /// - `USER_TRADE_UPDATE`
    /// - `USER_TRADE_UPDATE_ERROR`
    /// - `USER_TRADES`
    ///
    /// # Arguments
    ///
    /// * `chain` - Chain the token is on.
    /// * `token` - Address of the token to sell.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_wallet_sell(
        &self,
        chain: &Chain,
        token: &Address,
        request: &UserWalletSellRequest,
        options: Option<RequestOptions>,
    ) -> Result<UserWalletSellResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/user/wallets/{}/{}/sell", chain, token.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns another user's public profile by UUID or username. Requires a bearer token.
    ///
    /// ### Live updates
    ///
    /// Authenticated WebSocket clients can subscribe to `trades:completed` and receive `USER_TRADES` updates until unsubscribed or the connection closes. The topic is resolved for the authenticated user's completed trades, not for the profile identified by `idOrUsername`; no unauthenticated public profile stream exists.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `trades_completed` (`trades:completed`)
    ///
    /// Related messages:
    /// - `USER_TRADES`
    ///
    /// # Arguments
    ///
    /// * `id_or_username` - UUID or username of the profile to retrieve. An anonymous profile is returned only to its owner.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_get_profile_by_id(
        &self,
        id_or_username: &str,
        options: Option<RequestOptions>,
    ) -> Result<ProfileResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/user/{}", id_or_username),
                None,
                None,
                options,
            )
            .await
    }

    /// Requires bearer authentication. Creates a follow relationship from the authenticated user to the specified user and returns HTTP 204 with no response body on success.
    ///
    /// ### Live updates
    ///
    /// After a new follow is committed, authenticated clients subscribed to `user:profile` can receive asynchronous `USER_PROFILE` frames on the corresponding `user:{userId}` topics for both users. Each frame contains `topic`, `event` set to `USER_PROFILE`, `data` (`ProfileResponse`), and `meta`; delivery is best-effort, so HTTP 204 does not guarantee receipt. Repeating an existing follow returns HTTP 204 without publishing this update. The subscription remains active until the client unsubscribes using the acknowledgement's `subId` or the WebSocket connection closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user_profile` (`user:profile`)
    ///
    /// Related messages:
    /// - `USER_PROFILE`
    ///
    /// # Arguments
    ///
    /// * `user_id` - Identifier of the user to follow. Following yourself is rejected.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
    pub async fn user_follow(
        &self,
        user_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("v2/user/{}/follow", user_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Requires bearer authentication. Removes the authenticated user's follow relationship with the specified user. Returns `204 No Content` with no response body; returns `404` if no such follow relationship exists.
    ///
    /// ### Live updates
    ///
    /// After a successful unfollow, authenticated clients subscribed to either affected user's `user:profile` topic may receive an asynchronous `USER_PROFILE` broadcast on `user:{userId}` containing that user's updated profile in `data`. The subscription remains active until the client unsubscribes or the WebSocket closes.
    ///
    /// WebSocket relation: `related`.
    ///
    /// Related topics:
    /// - `user_profile` (`user:profile`)
    ///
    /// Related messages:
    /// - `USER_PROFILE`
    ///
    /// # Arguments
    ///
    /// * `user_id` - Identifier of the user to unfollow.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
    pub async fn user_unfollow(
        &self,
        user_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/user/{}/follow", user_id),
                None,
                None,
                options,
            )
            .await
    }
}
