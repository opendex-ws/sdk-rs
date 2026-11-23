pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChartMarkerZero {
    #[serde(flatten)]
    pub chart_marker_swap_fields: ChartMarkerSwap,
    pub kind: ChartMarkerZeroKind,
}

impl ChartMarkerZero {
    pub fn builder() -> ChartMarkerZeroBuilder {
        <ChartMarkerZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChartMarkerZeroBuilder {
    chart_marker_swap_fields: Option<ChartMarkerSwap>,
    kind: Option<ChartMarkerZeroKind>,
}

impl ChartMarkerZeroBuilder {
    pub fn chart_marker_swap_fields(mut self, value: ChartMarkerSwap) -> Self {
        self.chart_marker_swap_fields = Some(value);
        self
    }

    pub fn kind(mut self, value: ChartMarkerZeroKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChartMarkerZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chart_marker_swap_fields`](ChartMarkerZeroBuilder::chart_marker_swap_fields)
    /// - [`kind`](ChartMarkerZeroBuilder::kind)
    pub fn build(self) -> Result<ChartMarkerZero, BuildError> {
        Ok(ChartMarkerZero {
            chart_marker_swap_fields: self
                .chart_marker_swap_fields
                .ok_or_else(|| BuildError::missing_field("chart_marker_swap_fields"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
