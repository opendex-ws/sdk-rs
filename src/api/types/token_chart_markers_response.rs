pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenChartMarkersResponse {
    /// Start of the window actually read, Unix epoch seconds.
    pub from: i64,
    /// Markers to draw on the chart, oldest first.
    pub markers: Vec<ChartMarker>,
    /// End of the window actually read, as Unix epoch seconds.
    pub to: i64,
    /// Whether the requested window was clamped to the maximum.
    pub truncated: bool,
}

impl TokenChartMarkersResponse {
    pub fn builder() -> TokenChartMarkersResponseBuilder {
        <TokenChartMarkersResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenChartMarkersResponseBuilder {
    from: Option<i64>,
    markers: Option<Vec<ChartMarker>>,
    to: Option<i64>,
    truncated: Option<bool>,
}

impl TokenChartMarkersResponseBuilder {
    pub fn from(mut self, value: i64) -> Self {
        self.from = Some(value);
        self
    }

    pub fn markers(mut self, value: Vec<ChartMarker>) -> Self {
        self.markers = Some(value);
        self
    }

    pub fn to(mut self, value: i64) -> Self {
        self.to = Some(value);
        self
    }

    pub fn truncated(mut self, value: bool) -> Self {
        self.truncated = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenChartMarkersResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`from`](TokenChartMarkersResponseBuilder::from)
    /// - [`markers`](TokenChartMarkersResponseBuilder::markers)
    /// - [`to`](TokenChartMarkersResponseBuilder::to)
    /// - [`truncated`](TokenChartMarkersResponseBuilder::truncated)
    pub fn build(self) -> Result<TokenChartMarkersResponse, BuildError> {
        Ok(TokenChartMarkersResponse {
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            markers: self
                .markers
                .ok_or_else(|| BuildError::missing_field("markers"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
            truncated: self
                .truncated
                .ok_or_else(|| BuildError::missing_field("truncated"))?,
        })
    }
}
