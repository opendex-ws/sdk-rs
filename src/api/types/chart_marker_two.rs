pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChartMarkerTwo {
    #[serde(flatten)]
    pub chart_marker_user_swap_fields: ChartMarkerUserSwap,
    pub kind: ChartMarkerTwoKind,
}

impl ChartMarkerTwo {
    pub fn builder() -> ChartMarkerTwoBuilder {
        <ChartMarkerTwoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChartMarkerTwoBuilder {
    chart_marker_user_swap_fields: Option<ChartMarkerUserSwap>,
    kind: Option<ChartMarkerTwoKind>,
}

impl ChartMarkerTwoBuilder {
    pub fn chart_marker_user_swap_fields(mut self, value: ChartMarkerUserSwap) -> Self {
        self.chart_marker_user_swap_fields = Some(value);
        self
    }

    pub fn kind(mut self, value: ChartMarkerTwoKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChartMarkerTwo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chart_marker_user_swap_fields`](ChartMarkerTwoBuilder::chart_marker_user_swap_fields)
    /// - [`kind`](ChartMarkerTwoBuilder::kind)
    pub fn build(self) -> Result<ChartMarkerTwo, BuildError> {
        Ok(ChartMarkerTwo {
            chart_marker_user_swap_fields: self
                .chart_marker_user_swap_fields
                .ok_or_else(|| BuildError::missing_field("chart_marker_user_swap_fields"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
