use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct TelegramV2Client {
    pub http_client: HttpClient,
}

impl TelegramV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn telegram_list_chats(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<TelegramChatsResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/telegram/chats", None, None, options)
            .await
    }

    pub async fn telegram_sync_chats(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<TelegramChatsResponse, ApiError> {
        self.http_client
            .execute_request(Method::POST, "v2/telegram/chats/sync", None, None, options)
            .await
    }

    pub async fn telegram_set_chat_enabled(
        &self,
        chat_id: i64,
        request: &SetEnabledRequest,
        options: Option<RequestOptions>,
    ) -> Result<SetEnabledResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/telegram/chats/{}/enabled", chat_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn telegram_get_filter(
        &self,
        chat_id: i64,
        options: Option<RequestOptions>,
    ) -> Result<FilterResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/telegram/chats/{}/filter", chat_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn telegram_update_filter(
        &self,
        chat_id: i64,
        request: &UpdateFilterRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdateFilterResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("v2/telegram/chats/{}/filter", chat_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn telegram_chat_participants(
        &self,
        chat_id: i64,
        options: Option<RequestOptions>,
    ) -> Result<ParticipantsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/telegram/chats/{}/participants", chat_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn telegram_chat_topics(
        &self,
        chat_id: i64,
        options: Option<RequestOptions>,
    ) -> Result<TopicsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/telegram/chats/{}/topics", chat_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn telegram_login(
        &self,
        request: &LoginRequest,
        options: Option<RequestOptions>,
    ) -> Result<LoginResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/telegram/login",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn telegram_login_status(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<LoginStatusResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/telegram/login/status", None, None, options)
            .await
    }

    pub async fn telegram_verify_login(
        &self,
        request: &VerifyLoginRequest,
        options: Option<RequestOptions>,
    ) -> Result<LoginResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/telegram/login/verify",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn telegram_logout(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<LogoutResponse, ApiError> {
        self.http_client
            .execute_request(Method::POST, "v2/telegram/logout", None, None, options)
            .await
    }
}
