pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ChartMarker {
    ChartMarkerZero(ChartMarkerZero),

    ChartMarkerOne(ChartMarkerOne),

    ChartMarkerTwo(ChartMarkerTwo),

    ChartMarkerThree(ChartMarkerThree),

    ChartMarkerFour(ChartMarkerFour),

    ChartMarkerFive(ChartMarkerFive),

    ChartMarkerSix(ChartMarkerSix),
}

impl ChartMarker {
    pub fn is_chart_marker_zero(&self) -> bool {
        matches!(self, Self::ChartMarkerZero(_))
    }

    pub fn is_chart_marker_one(&self) -> bool {
        matches!(self, Self::ChartMarkerOne(_))
    }

    pub fn is_chart_marker_two(&self) -> bool {
        matches!(self, Self::ChartMarkerTwo(_))
    }

    pub fn is_chart_marker_three(&self) -> bool {
        matches!(self, Self::ChartMarkerThree(_))
    }

    pub fn is_chart_marker_four(&self) -> bool {
        matches!(self, Self::ChartMarkerFour(_))
    }

    pub fn is_chart_marker_five(&self) -> bool {
        matches!(self, Self::ChartMarkerFive(_))
    }

    pub fn is_chart_marker_six(&self) -> bool {
        matches!(self, Self::ChartMarkerSix(_))
    }

    pub fn as_chart_marker_zero(&self) -> Option<&ChartMarkerZero> {
        match self {
            Self::ChartMarkerZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_chart_marker_zero(self) -> Option<ChartMarkerZero> {
        match self {
            Self::ChartMarkerZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_chart_marker_one(&self) -> Option<&ChartMarkerOne> {
        match self {
            Self::ChartMarkerOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_chart_marker_one(self) -> Option<ChartMarkerOne> {
        match self {
            Self::ChartMarkerOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_chart_marker_two(&self) -> Option<&ChartMarkerTwo> {
        match self {
            Self::ChartMarkerTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_chart_marker_two(self) -> Option<ChartMarkerTwo> {
        match self {
            Self::ChartMarkerTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_chart_marker_three(&self) -> Option<&ChartMarkerThree> {
        match self {
            Self::ChartMarkerThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_chart_marker_three(self) -> Option<ChartMarkerThree> {
        match self {
            Self::ChartMarkerThree(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_chart_marker_four(&self) -> Option<&ChartMarkerFour> {
        match self {
            Self::ChartMarkerFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_chart_marker_four(self) -> Option<ChartMarkerFour> {
        match self {
            Self::ChartMarkerFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_chart_marker_five(&self) -> Option<&ChartMarkerFive> {
        match self {
            Self::ChartMarkerFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_chart_marker_five(self) -> Option<ChartMarkerFive> {
        match self {
            Self::ChartMarkerFive(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_chart_marker_six(&self) -> Option<&ChartMarkerSix> {
        match self {
            Self::ChartMarkerSix(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_chart_marker_six(self) -> Option<ChartMarkerSix> {
        match self {
            Self::ChartMarkerSix(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for ChartMarker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ChartMarkerZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ChartMarkerOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ChartMarkerTwo(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ChartMarkerThree(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ChartMarkerFour(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ChartMarkerFive(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ChartMarkerSix(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
