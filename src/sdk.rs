//! Combined REST + realtime facade.

use crate::api::resources::ApiClient;
use crate::api::types::WalletWithdrawResponse;
use crate::core::HttpClient;
use crate::realtime::{SessionOptions, Transport};
use crate::rest_snapshot::RestSnapshotSource;
use crate::sdk_error::SdkError;
use crate::withdrawals::{prepare_wallet_withdrawal_exact, ExactWalletWithdrawRequest};
use crate::{ApiClientBuilder, ApiError};

/// One SDK surface with generated REST and REST-backed realtime snapshots.
pub struct OpenDexSdk {
    pub rest: ApiClient,
    pub snapshots: RestSnapshotSource,
    http: HttpClient,
}

impl OpenDexSdk {
    /// Create the combined client with shared base URL, token, and API key.
    pub fn new(
        base_url: impl Into<String>,
        token: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Result<Self, ApiError> {
        let base_url = base_url.into();
        let token = token.into();
        let api_key = api_key.into();
        let rest = ApiClientBuilder::new(base_url.clone())
            .token(token.clone())
            .api_key(api_key.clone())
            .build()?;
        let http = HttpClient::new(rest.config.clone())?;
        let snapshots = RestSnapshotSource::from_http(http.clone());
        Ok(Self {
            rest,
            snapshots,
            http,
        })
    }

    /// Rebuild the facade with a rotated JWT while preserving base URL, API
    /// key, headers, timeout, and retry settings.
    pub fn with_token(&self, token: impl Into<String>) -> Result<Self, ApiError> {
        let mut config = self.rest.config.clone();
        config.token = Some(token.into());
        let rest = ApiClient::new(config.clone())?;
        let http = HttpClient::new(config.clone())?;
        let snapshots = RestSnapshotSource::from_http(http.clone());
        Ok(Self {
            rest,
            snapshots,
            http,
        })
    }

    /// Standard realtime options with the REST snapshot source wired in.
    pub fn session_options(&self, transport: Box<dyn Transport>) -> SessionOptions {
        SessionOptions::new(transport)
            .with_standard_rules()
            .with_snapshot_provider(self.snapshots.clone().snapshot_fetch())
    }

    /// Prepare a native or token withdrawal with an exact decimal amount.
    ///
    /// Use this instead of the generated `prepare_wallet_withdrawal` when the
    /// amount came from user input, especially on RH where 18 decimals are
    /// allowed.
    pub async fn prepare_wallet_withdrawal_exact(
        &self,
        request: &ExactWalletWithdrawRequest,
    ) -> Result<WalletWithdrawResponse, SdkError> {
        prepare_wallet_withdrawal_exact(&self.http, request).await
    }
}
