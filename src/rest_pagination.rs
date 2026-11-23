//! Cursor pagination helpers for REST endpoints that the generator emits as raw pages.

use crate::api::resources::scanner_v2::ScannerV2Client;
use crate::api::types::{ScannerItem, ScannerTokensRequest};
use crate::core::RequestOptions;
use crate::ApiError;

impl ScannerV2Client {
    /// Fetch every scanner token page by following `nextCursor`.
    pub async fn scanner_tokens_all(
        &self,
        request: &ScannerTokensRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vec<ScannerItem>, ApiError> {
        let mut cursor = request.cursor.clone();
        let mut items = Vec::new();
        loop {
            let mut page_request = request.clone();
            page_request.cursor = cursor;
            let page = self.scanner_tokens(&page_request, options.clone()).await?;
            items.extend(page.scanner_tokens_snapshot_fields.tokens);
            cursor = page.cursor_pagination_fields.next_cursor;
            if cursor.is_none() {
                break;
            }
        }
        Ok(items)
    }
}

use crate::api::resources::token_v2::TokenV2Client;
use crate::api::types::{
    Chain, TokenCallsQueryRequest, TokenHolder, TokenHoldersQueryRequest, TokenSwap,
    TokenSwapsQueryRequest, WatchlistCallItem,
};

impl TokenV2Client {
    /// Fetch every call page by following `nextCursor`.
    pub async fn token_calls_all(
        &self,
        chain: &Chain,
        address: &str,
        request: &TokenCallsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vec<WatchlistCallItem>, ApiError> {
        let mut cursor = request.cursor.clone();
        let mut items = Vec::new();
        loop {
            let mut page_request = request.clone();
            page_request.cursor = cursor;
            let page = self
                .token_calls(chain, address, &page_request, options.clone())
                .await?;
            items.extend(page.calls);
            cursor = page.cursor_pagination_fields.next_cursor;
            if cursor.is_none() {
                break;
            }
        }
        Ok(items)
    }

    /// Fetch every holder page by following `nextCursor`.
    pub async fn token_holders_all(
        &self,
        chain: &Chain,
        address: &str,
        request: &TokenHoldersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vec<TokenHolder>, ApiError> {
        let mut cursor = request.cursor.clone();
        let mut items = Vec::new();
        loop {
            let mut page_request = request.clone();
            page_request.cursor = cursor;
            let page = self
                .token_holders(chain, address, &page_request, options.clone())
                .await?;
            items.extend(page.token_holders_snapshot_fields.holders);
            cursor = page.cursor_pagination_fields.next_cursor;
            if cursor.is_none() {
                break;
            }
        }
        Ok(items)
    }

    /// Fetch every swap page by following `nextCursor`.
    pub async fn token_swaps_all(
        &self,
        chain: &Chain,
        address: &str,
        request: &TokenSwapsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vec<TokenSwap>, ApiError> {
        let mut cursor = request.cursor.clone();
        let mut items = Vec::new();
        loop {
            let mut page_request = request.clone();
            page_request.cursor = cursor;
            let page = self
                .token_swaps(chain, address, &page_request, options.clone())
                .await?;
            items.extend(page.swaps);
            cursor = page
                .cursor_pagination_with_limit_fields
                .cursor_pagination_fields
                .next_cursor;
            if cursor.is_none() {
                break;
            }
        }
        Ok(items)
    }
}
