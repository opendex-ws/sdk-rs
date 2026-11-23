use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct CustomSignalsV2Client {
    pub http_client: HttpClient,
}

impl CustomSignalsV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Send this request to the owning organization's host. Protected integrations
    /// require an `X-API-Key` Platform key with the exact `custom-signals:write`
    /// scope and a grant to this integration. The `*` scope does not include this
    /// permission. Public integrations ignore supplied credentials. Public mode
    /// permits caller creation and caller avatar changes. Calls still belong to
    /// the host organization. Webhook protection controls submission, not read access.
    ///
    /// Custom metadata fields belong at the JSON root and must match the active
    /// integration schema. Do not send a nested `callerMeta` object or a schema
    /// revision. Numbers are numeric values, with at most 20 integer digits and 18
    /// fractional digits. The request must be uncompressed `application/json`
    /// and must not exceed 1 MiB.
    ///
    /// A 201 response confirms that the call and its delivery event are stored.
    /// Feed delivery is asynchronous. `acceptedAt` is the server acceptance time
    /// associated with the resolved price snapshot. There is no producer
    /// idempotency key: repeating a request can create another call, including
    /// after a lost response. An avatar warning does not reject the accepted call.
    ///
    /// # Arguments
    ///
    /// * `integration_id` - Integration ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create_custom_signal_call(
        &self,
        integration_id: &str,
        request: &CustomSignalWebhookRequest,
        options: Option<RequestOptions>,
    ) -> Result<CustomSignalWebhookResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/custom-signals/{}/calls", integration_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
