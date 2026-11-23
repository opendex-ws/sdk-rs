pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChartMarkerFour {
    #[serde(flatten)]
    pub chart_marker_thesis_fields: ChartMarkerThesis,
    pub kind: ChartMarkerFourKind,
}

impl ChartMarkerFour {
    pub fn builder() -> ChartMarkerFourBuilder {
        <ChartMarkerFourBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChartMarkerFourBuilder {
    chart_marker_thesis_fields: Option<ChartMarkerThesis>,
    kind: Option<ChartMarkerFourKind>,
}

impl ChartMarkerFourBuilder {
    pub fn chart_marker_thesis_fields(mut self, value: ChartMarkerThesis) -> Self {
        self.chart_marker_thesis_fields = Some(value);
        self
    }

    pub fn kind(mut self, value: ChartMarkerFourKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChartMarkerFour`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chart_marker_thesis_fields`](ChartMarkerFourBuilder::chart_marker_thesis_fields)
    /// - [`kind`](ChartMarkerFourBuilder::kind)
    pub fn build(self) -> Result<ChartMarkerFour, BuildError> {
        Ok(ChartMarkerFour {
            chart_marker_thesis_fields: self
                .chart_marker_thesis_fields
                .ok_or_else(|| BuildError::missing_field("chart_marker_thesis_fields"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
