use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct AccountV2Client {
    pub http_client: HttpClient,
}

impl AccountV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn account_get_wallets(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<WalletsResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v2/account/wallets", None, None, options)
            .await
    }

    pub async fn account_update_wallet_selected(
        &self,
        chain: &SupportedChainName,
        address: &Address,
        request: &UpdateWalletSelectedRequest,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v2/account/wallets/{}/{}/selected", chain, address.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
