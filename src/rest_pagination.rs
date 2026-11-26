//! Cursor pagination helpers for REST endpoints that the generator emits as raw pages.

use crate::api::resources::scanner_v_2::ScannerV2Client;
use crate::api::types::{ScannerItem, ScannerTokensRequest};
use crate::core::RequestOptions;
use crate::ApiError;

/// Streaming scanner pager. Fetch one page at a time to keep memory bounded.
pub struct ScannerTokensPager<'a> {
    client: &'a ScannerV2Client,
    request: ScannerTokensRequest,
    options: Option<RequestOptions>,
    cursor: Option<String>,
    done: bool,
}

impl ScannerTokensPager<'_> {
    /// Fetch the next page. `None` means the cursor stream is exhausted.
    pub async fn next_page(&mut self) -> Result<Option<Vec<ScannerItem>>, ApiError> {
        if self.done {
            return Ok(None);
        }
        let mut page_request = self.request.clone();
        page_request.cursor = self.cursor.clone();
        let page = self
            .client
            .scanner_tokens(&page_request, self.options.clone())
            .await?;
        self.cursor = page.cursor_pagination_fields.next_cursor;
        if self.cursor.is_none() {
            self.done = true;
        }
        Ok(Some(page.scanner_tokens_snapshot_fields.tokens))
    }
}

impl ScannerV2Client {
    /// Create a bounded-memory scanner pager.
    pub fn scanner_tokens_pager(
        &self,
        request: &ScannerTokensRequest,
        options: Option<RequestOptions>,
    ) -> ScannerTokensPager<'_> {
        ScannerTokensPager {
            client: self,
            request: request.clone(),
            options,
            cursor: request.cursor.clone(),
            done: false,
        }
    }

    /// Convenience: collect every scanner token page. Prefer
    /// `scanner_tokens_pager` for large feeds.
    pub async fn scanner_tokens_all(
        &self,
        request: &ScannerTokensRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vec<ScannerItem>, ApiError> {
        let mut pager = self.scanner_tokens_pager(request, options);
        let mut items = Vec::new();
        while let Some(page) = pager.next_page().await? {
            items.extend(page);
        }
        Ok(items)
    }
}

use crate::api::resources::token_v_2::TokenV2Client;
use crate::api::types::{
    Chain, TokenCallsQueryRequest, TokenHolder, TokenHoldersQueryRequest, TokenSwap,
    TokenSwapsQueryRequest, WatchlistCallItem,
};

/// Streaming token-swaps pager. Fetch one page at a time to keep memory bounded.
pub struct TokenSwapsPager<'a> {
    client: &'a TokenV2Client,
    chain: Chain,
    address: String,
    request: TokenSwapsQueryRequest,
    options: Option<RequestOptions>,
    cursor: Option<String>,
    done: bool,
}

impl TokenSwapsPager<'_> {
    /// Fetch the next page. `None` means the cursor stream is exhausted.
    pub async fn next_page(&mut self) -> Result<Option<Vec<TokenSwap>>, ApiError> {
        if self.done {
            return Ok(None);
        }
        let mut page_request = self.request.clone();
        page_request.cursor = self.cursor.clone();
        let page = self
            .client
            .token_swaps(
                &self.chain,
                &self.address,
                &page_request,
                self.options.clone(),
            )
            .await?;
        self.cursor = page
            .cursor_pagination_with_limit_fields
            .cursor_pagination_fields
            .next_cursor;
        if self.cursor.is_none() {
            self.done = true;
        }
        Ok(Some(page.swaps))
    }
}

impl TokenV2Client {
    /// Fetch one calls page and its next cursor.
    pub async fn token_calls_page(
        &self,
        chain: &Chain,
        address: &str,
        request: &TokenCallsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<(Vec<WatchlistCallItem>, Option<String>), ApiError> {
        let page = self.token_calls(chain, address, request, options).await?;
        Ok((page.calls, page.cursor_pagination_fields.next_cursor))
    }

    /// Fetch one holders page and its next cursor.
    pub async fn token_holders_page(
        &self,
        chain: &Chain,
        address: &str,
        request: &TokenHoldersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<(Vec<TokenHolder>, Option<String>), ApiError> {
        let page = self.token_holders(chain, address, request, options).await?;
        Ok((
            page.token_holders_snapshot_fields.holders,
            page.cursor_pagination_fields.next_cursor,
        ))
    }

    /// Create a bounded-memory token-swaps pager.
    pub fn token_swaps_pager(
        &self,
        chain: &Chain,
        address: &str,
        request: &TokenSwapsQueryRequest,
        options: Option<RequestOptions>,
    ) -> TokenSwapsPager<'_> {
        TokenSwapsPager {
            client: self,
            chain: chain.clone(),
            address: address.to_string(),
            request: request.clone(),
            options,
            cursor: request.cursor.clone(),
            done: false,
        }
    }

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

    /// Convenience: collect every swap page. Prefer `token_swaps_pager` for
    /// large feeds.
    pub async fn token_swaps_all(
        &self,
        chain: &Chain,
        address: &str,
        request: &TokenSwapsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vec<TokenSwap>, ApiError> {
        let mut pager = self.token_swaps_pager(chain, address, request, options);
        let mut items = Vec::new();
        while let Some(page) = pager.next_page().await? {
            items.extend(page);
        }
        Ok(items)
    }
}
