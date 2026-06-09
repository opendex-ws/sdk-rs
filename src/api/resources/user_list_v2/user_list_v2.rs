use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct UserListV2Client {
    pub http_client: HttpClient,
}

impl UserListV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn user_list_list(
        &self,
        request: &UserListListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedUserListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/user-list",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn user_list_create(
        &self,
        request: &CreateUserListRequest,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/user-list",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn user_list_update(
        &self,
        id: &str,
        request: &CreateUserListRequest,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("v2/user-list/{}", id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    pub async fn user_list_delete(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<IdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/user-list/{}", id),
                None,
                None,
                options,
            )
            .await
    }
}
