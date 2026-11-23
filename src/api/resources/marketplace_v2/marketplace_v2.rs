use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct MarketplaceV2Client {
    pub http_client: HttpClient,
}

impl MarketplaceV2Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Saves or unsaves a visible marketplace listing for the authenticated user. The saved field is required. Send saved=`false` to remove the bookmark. This endpoint remains available after subscription for later bookmark changes. Unknown body fields are rejected.
    ///
    /// # Arguments
    ///
    /// * `listing_id` - Marketplace listing ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn saved(
        &self,
        listing_id: &str,
        request: &MarketplaceSavedRequest,
        options: Option<RequestOptions>,
    ) -> Result<MarketplaceViewer, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("v2/marketplace/listings/{}/saved", listing_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Creates a Solana subscription bot from the listing source and bookmarks the listing in the same transaction. The request reuses bot creation chain configuration and accepts omitted, `null`, or supplied limits; source and saved are rejected as unknown fields. A failed subscription leaves no new bookmark. Existing duplicate-subscription behavior is preserved.
    ///
    /// # Arguments
    ///
    /// * `listing_id` - Marketplace listing ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn subscribe(
        &self,
        listing_id: &str,
        request: &MarketplaceSubscribeRequest,
        options: Option<RequestOptions>,
    ) -> Result<MarketplaceSubscribeResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/marketplace/listings/{}/subscribe", listing_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns one cursor page of marketplace swarms. PUBLIC allows anonymous access and accepts optional bearer authentication for viewer state. ACTIVE, SAVED, OWNED, PUBLISHED_OWNED, and PRIVATE_OWNED require bearer authentication. Pages contain at most 20 items. Pass the returned cursor unchanged with the same filters; a changed catalog can invalidate it. SQL first selects eligible list IDs, then price-tracker filters and paginates at most 10000 candidates. Percentage filters use public units from 0 through 100. `minWinRatePct` must not exceed `maxWinRatePct`.
    ///
    /// # Arguments
    ///
    /// * `view` - Catalog view. Defaults to PUBLIC.
    /// * `cursor` - Opaque cursor from the preceding page.
    /// * `creator` - Case-insensitive creator search, at most 255 bytes.
    /// * `publisher` - Exact publisher UUID or username.
    /// * `min_performance` - Minimum ranking performance score from 0 through 30.
    /// * `min_win_rate_pct` - Minimum win rate percentage from 0 through 100.
    /// * `max_win_rate_pct` - Maximum win rate percentage from 0 through 100.
    /// * `min_users` - Minimum distinct users with active subscription bots.
    /// * `max_stop_out_rate_pct` - Maximum stop-out percentage from 0 through 100.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn browse(
        &self,
        request: &BrowseQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<MarketplaceListsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/marketplace/lists",
                None,
                QueryBuilder::new()
                    .serialize("view", request.view.clone())
                    .serialize("cursor", request.cursor.clone())
                    .serialize("creator", request.creator.clone())
                    .serialize("publisher", request.publisher.clone())
                    .serialize("minPerformance", request.min_performance.clone())
                    .serialize("minWinRatePct", request.min_win_rate_pct.clone())
                    .serialize("maxWinRatePct", request.max_win_rate_pct.clone())
                    .serialize("activity", request.activity.clone())
                    .serialize("minUsers", request.min_users.clone())
                    .serialize("maxStopOutRatePct", request.max_stop_out_rate_pct.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns a published swarm to any viewer. Optional bearer authentication adds owner, bookmark, and subscription state. Owners can also read their active private list. The list `photoId` is readable through the existing /v2/avatar/{photoId} endpoint.
    ///
    /// # Arguments
    ///
    /// * `list_id` - Canonical UserList ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn detail(
        &self,
        list_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<MarketplaceList, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/marketplace/lists/{}", list_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns one cursor page of calls for a visible marketplace swarm. Authentication is optional. Only the source owner receives caller identities and private trigger context; anonymous viewers and subscribers receive the redacted projection. Pass cursors unchanged with the same feed filters.
    ///
    /// # Arguments
    ///
    /// * `list_id` - Original swarm list ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_feed(
        &self,
        list_id: &str,
        request: &GetFeedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<MarketplaceFeedResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/marketplace/lists/{}/feed", list_id),
                None,
                QueryBuilder::new()
                    .serialize("filters", Some(request.filters.clone()))
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Publishes an active list owned by the authenticated user, or updates its optional marketplace description. The marketplace title always comes from the current list name; clients cannot supply a separate title. Unknown body fields are rejected.
    ///
    /// # Arguments
    ///
    /// * `list_id` - Canonical UserList ID
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn publish(
        &self,
        list_id: &str,
        request: &MarketplacePublicationRequest,
        options: Option<RequestOptions>,
    ) -> Result<MarketplaceList, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("v2/marketplace/lists/{}/publication", list_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
