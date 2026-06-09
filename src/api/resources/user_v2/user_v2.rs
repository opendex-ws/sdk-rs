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

    pub async fn user_get_favourites(
        &self,
        request: &UserGetFavouritesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedFavouriteResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/user/favourites",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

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

    pub async fn user_remove_favourite(
        &self,
        chain: &SupportedChainName,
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

    pub async fn user_get_profile(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<ProfileResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/user/profile", None, None, options)
            .await
    }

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

    pub async fn user_get_settings(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<SettingsResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/user/settings", None, None, options)
            .await
    }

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

    pub async fn user_get_stats(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<TradeStatsResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/user/stats", None, None, options)
            .await
    }

    pub async fn user_get_trade_configs(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<TradeConfigsResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/user/trade-configs", None, None, options)
            .await
    }

    /// Creates a new trade config preset. Max 10 configs per user. If `default` is `true`, any existing default config is automatically cleared first (only one default allowed). The default config is used as fallback when buying without explicit `configId` or `position`. Returns 409 if the name is already taken or the config limit is reached.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_create_trade_config(
        &self,
        request: &V2CreateTradeConfigRequest,
        options: Option<RequestOptions>,
    ) -> Result<V2TradeConfigResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/user/trade-configs",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns the trade config marked as `default: true`, if one exists. The default config is used as a fallback when creating a buy order via `POST /v2/trade/{chain}/buy` without an explicit `configId` or `position`. Only one config can be the default at a time — setting a new default automatically clears the previous one. Returns 404 if no default is set.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_get_default_trade_config(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<V2TradeConfigResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/user/trade-configs/default",
                None,
                None,
                options,
            )
            .await
    }

    /// Updates an existing trade config. All fields are optional — only provided fields are changed. If `default` is set to `true`, any existing default config is automatically cleared first (only one default allowed). Setting `default` to `false` removes the default designation from this config.
    ///
    /// # Arguments
    ///
    /// * `config_id` - Trade config ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn user_update_trade_config(
        &self,
        config_id: &str,
        request: &V2UpdateTradeConfigRequest,
        options: Option<RequestOptions>,
    ) -> Result<V2TradeConfigResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("v2/user/trade-configs/{}", config_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn user_delete_trade_config(
        &self,
        config_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/user/trade-configs/{}", config_id),
                None,
                None,
                options,
            )
            .await
    }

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
                    .serialize("botType", request.bot_type.clone())
                    .build(),
                options,
            )
            .await
    }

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
