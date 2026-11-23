pub use crate::prelude::*;

/// Signed CLOB request headers. The client calls `url` with these headers.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PolymarketClobHeaders {
    /// `POLY_*` authentication headers.
    pub headers: HashMap<String, String>,
    pub url: String,
}

impl PolymarketClobHeaders {
    pub fn builder() -> PolymarketClobHeadersBuilder {
        <PolymarketClobHeadersBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketClobHeadersBuilder {
    headers: Option<HashMap<String, String>>,
    url: Option<String>,
}

impl PolymarketClobHeadersBuilder {
    pub fn headers(mut self, value: HashMap<String, String>) -> Self {
        self.headers = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketClobHeaders`].
    /// This method will fail if any of the following fields are not set:
    /// - [`headers`](PolymarketClobHeadersBuilder::headers)
    /// - [`url`](PolymarketClobHeadersBuilder::url)
    pub fn build(self) -> Result<PolymarketClobHeaders, BuildError> {
        Ok(PolymarketClobHeaders {
            headers: self
                .headers
                .ok_or_else(|| BuildError::missing_field("headers"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
        })
    }
}
