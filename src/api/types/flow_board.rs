pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct FlowBoard {
    #[serde(rename = "generatedAtMs")]
    pub generated_at_ms: i64,
    pub rows: Vec<FlowRow>,
    pub stale: bool,
    pub window: String,
}

impl FlowBoard {
    pub fn builder() -> FlowBoardBuilder {
        <FlowBoardBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FlowBoardBuilder {
    generated_at_ms: Option<i64>,
    rows: Option<Vec<FlowRow>>,
    stale: Option<bool>,
    window: Option<String>,
}

impl FlowBoardBuilder {
    pub fn generated_at_ms(mut self, value: i64) -> Self {
        self.generated_at_ms = Some(value);
        self
    }

    pub fn rows(mut self, value: Vec<FlowRow>) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn stale(mut self, value: bool) -> Self {
        self.stale = Some(value);
        self
    }

    pub fn window(mut self, value: impl Into<String>) -> Self {
        self.window = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`FlowBoard`].
    /// This method will fail if any of the following fields are not set:
    /// - [`generated_at_ms`](FlowBoardBuilder::generated_at_ms)
    /// - [`rows`](FlowBoardBuilder::rows)
    /// - [`stale`](FlowBoardBuilder::stale)
    /// - [`window`](FlowBoardBuilder::window)
    pub fn build(self) -> Result<FlowBoard, BuildError> {
        Ok(FlowBoard {
            generated_at_ms: self
                .generated_at_ms
                .ok_or_else(|| BuildError::missing_field("generated_at_ms"))?,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
            stale: self
                .stale
                .ok_or_else(|| BuildError::missing_field("stale"))?,
            window: self
                .window
                .ok_or_else(|| BuildError::missing_field("window"))?,
        })
    }
}
