pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct HistoryDownloadObject {
    #[serde(rename = "rowCount")]
    pub row_count: i64,
    pub sha256: String,
    /// HTTPS GET. Send no Authorization header. Stops working at `expiresAt`.
    pub url: String,
    #[serde(rename = "windowEnd")]
    pub window_end: i64,
    #[serde(rename = "windowStart")]
    pub window_start: i64,
}

impl HistoryDownloadObject {
    pub fn builder() -> HistoryDownloadObjectBuilder {
        <HistoryDownloadObjectBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HistoryDownloadObjectBuilder {
    row_count: Option<i64>,
    sha256: Option<String>,
    url: Option<String>,
    window_end: Option<i64>,
    window_start: Option<i64>,
}

impl HistoryDownloadObjectBuilder {
    pub fn row_count(mut self, value: i64) -> Self {
        self.row_count = Some(value);
        self
    }

    pub fn sha256(mut self, value: impl Into<String>) -> Self {
        self.sha256 = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn window_end(mut self, value: i64) -> Self {
        self.window_end = Some(value);
        self
    }

    pub fn window_start(mut self, value: i64) -> Self {
        self.window_start = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`HistoryDownloadObject`].
    /// This method will fail if any of the following fields are not set:
    /// - [`row_count`](HistoryDownloadObjectBuilder::row_count)
    /// - [`sha256`](HistoryDownloadObjectBuilder::sha256)
    /// - [`url`](HistoryDownloadObjectBuilder::url)
    /// - [`window_end`](HistoryDownloadObjectBuilder::window_end)
    /// - [`window_start`](HistoryDownloadObjectBuilder::window_start)
    pub fn build(self) -> Result<HistoryDownloadObject, BuildError> {
        Ok(HistoryDownloadObject {
            row_count: self
                .row_count
                .ok_or_else(|| BuildError::missing_field("row_count"))?,
            sha256: self
                .sha256
                .ok_or_else(|| BuildError::missing_field("sha256"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
            window_end: self
                .window_end
                .ok_or_else(|| BuildError::missing_field("window_end"))?,
            window_start: self
                .window_start
                .ok_or_else(|| BuildError::missing_field("window_start"))?,
        })
    }
}
