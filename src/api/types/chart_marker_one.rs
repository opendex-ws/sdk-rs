pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChartMarkerOne {
    #[serde(flatten)]
    pub chart_marker_swap_fields: ChartMarkerSwap,
    pub kind: ChartMarkerOneKind,
}

impl ChartMarkerOne {
    pub fn builder() -> ChartMarkerOneBuilder {
        <ChartMarkerOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChartMarkerOneBuilder {
    chart_marker_swap_fields: Option<ChartMarkerSwap>,
    kind: Option<ChartMarkerOneKind>,
}

impl ChartMarkerOneBuilder {
    pub fn chart_marker_swap_fields(mut self, value: ChartMarkerSwap) -> Self {
        self.chart_marker_swap_fields = Some(value);
        self
    }

    pub fn kind(mut self, value: ChartMarkerOneKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChartMarkerOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chart_marker_swap_fields`](ChartMarkerOneBuilder::chart_marker_swap_fields)
    /// - [`kind`](ChartMarkerOneBuilder::kind)
    pub fn build(self) -> Result<ChartMarkerOne, BuildError> {
        Ok(ChartMarkerOne {
            chart_marker_swap_fields: self
                .chart_marker_swap_fields
                .ok_or_else(|| BuildError::missing_field("chart_marker_swap_fields"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
