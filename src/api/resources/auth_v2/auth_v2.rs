use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct AuthV2Client {
    pub http_client: HttpClient,
}

impl AuthV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Creates a Web3 wallet sign-in challenge. Send the returned message to the wallet for signing, then submit the signature and challenge details to the sign-in endpoint. This endpoint does not require an existing JWT and does not support partner JWT authentication.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn auth_challenge(
        &self,
        request: &AuthChallengeWeb3OnlyRequest,
        options: Option<RequestOptions>,
    ) -> Result<AuthChallengeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/auth/challenge",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Start a mobile-connect pairing from an authenticated desktop session. Authenticate with `Authorization: Bearer <desktop-session-token>` and send that exact same token in the required JSON body. The token is relayed to the phone only after a successful single-use claim.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn auth_mobile_connect_init(
        &self,
        request: &MobileConnectInitRequest,
        options: Option<RequestOptions>,
    ) -> Result<MobileConnectInitResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/auth/mobile-connect",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Step 3 of the mobile-connect flow: the phone calls this endpoint after scanning the QR code. This unauthenticated, single-use request uses the `pairingSecret` from the QR code to authenticate the claim and returns the desktop session token for the phone to use as its bearer credential.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn auth_mobile_connect_claim(
        &self,
        request: &MobileConnectClaimRequest,
        options: Option<RequestOptions>,
    ) -> Result<MobileConnectClaimResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/auth/mobile-connect/claim",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns the lifecycle status of a mobile-connect pairing to the authenticated desktop that initiated it. Unknown, expired, or differently owned pairing IDs are reported as `EXPIRED`.
    ///
    /// # Arguments
    ///
    /// * `pairing_id` - UUID pairing identifier returned by the mobile-connect init endpoint. Use the identifier from that pairing; an unknown, expired, or differently owned identifier returns `EXPIRED` rather than exposing pairing ownership.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn auth_mobile_connect_status(
        &self,
        pairing_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<MobileConnectStatusResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/auth/mobile-connect/{}/status", pairing_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Send the current JWT as `Authorization: Bearer <JWT>` with no request body. On success, the response body's `token` field contains a refreshed JWT for subsequent authenticated requests.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn auth_refresh(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<AuthRefreshResponse, ApiError> {
        self.http_client
            .execute_request(Method::POST, "v2/auth/refresh", None, None, options)
            .await
    }

    /// Verify a Web3 wallet signature or partner identity and return a JWT for authenticated API requests.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn auth_signin(
        &self,
        request: &AuthSigninRequest,
        options: Option<RequestOptions>,
    ) -> Result<AuthSigninResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/auth/signin",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
