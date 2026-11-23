pub use crate::prelude::*;

/// Event type. Always `CHART_MARKERS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastChartMarkersEventEvent {
    #[serde(rename = "CHART_MARKERS")]
    ChartMarkers,
}
impl fmt::Display for WsBroadcastChartMarkersEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ChartMarkers => "CHART_MARKERS",
        };
        write!(f, "{}", s)
    }
}
