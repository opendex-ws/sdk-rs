//! Combined REST + realtime facade.

use crate::api::resources::ApiClient;
use crate::realtime::{SessionOptions, Transport};
use crate::rest_snapshot::RestSnapshotSource;
use crate::{ApiClientBuilder, ApiError};

/// One SDK surface with generated REST and REST-backed realtime snapshots.
pub struct OpenDexSdk {
    pub rest: ApiClient,
    pub snapshots: RestSnapshotSource,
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
        let snapshots = RestSnapshotSource::new(
            base_url,
            Some(token),
            Some(api_key),
            vec![],
            reqwest::blocking::Client::new(),
        );
        Ok(Self { rest, snapshots })
    }

    /// Standard realtime options with the REST snapshot source wired in.
    pub fn session_options(&self, transport: Box<dyn Transport>) -> SessionOptions {
        SessionOptions::new(transport)
            .with_standard_rules()
            .with_snapshot_provider(self.snapshots.clone().snapshot_fetch())
    }
}
