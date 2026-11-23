use crate::api::*;
use crate::{ApiError, ByteStream, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct AvatarV2Client {
    pub http_client: HttpClient,
}

impl AvatarV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns image bytes for an avatar photo ID. Collection assets use IDs such as `collections:logos/prestocks/spacex.png` or `collections:mint:<mint>`. Pass the complete ID, including its prefix and path.
    ///
    /// # Arguments
    ///
    /// * `photo_id` - Avatar photo ID, including its prefix and slash-separated path. For example, `collections:logos/prestocks/spacex.png` or `collections:mint:<mint>`.
    /// * `w` - Requested width, 1 to 256 pixels, rounded up to a supported size
    /// * `h` - Requested height, 1 to 256 pixels, rounded up to a supported size
    /// * `fit` - Resize fit: cover or contain. Defaults to cover
    /// * `q` - Accepted image quality parameter, 1 to 100; output encoding uses the image service's standard quality
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Streaming file download (use .into_bytes() to collect or stream chunks)
    pub async fn avatar(
        &self,
        photo_id: &str,
        request: &AvatarQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ByteStream, ApiError> {
        self.http_client
            .execute_stream_request(
                Method::GET,
                &format!("v2/avatar/{}", photo_id),
                None,
                QueryBuilder::new()
                    .int("w", request.w.clone())
                    .int("h", request.h.clone())
                    .string("fit", request.fit.clone())
                    .int("q", request.q.clone())
                    .build(),
                options,
            )
            .await
    }
}
