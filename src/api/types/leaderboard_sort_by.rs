pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LeaderboardSortBy {
    WinRate,
    TotalCalls,
    AverageReturn,
    HighestReturn,
    PerformanceScore,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for LeaderboardSortBy {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::WinRate => serializer.serialize_str("WIN_RATE"),
            Self::TotalCalls => serializer.serialize_str("TOTAL_CALLS"),
            Self::AverageReturn => serializer.serialize_str("AVERAGE_RETURN"),
            Self::HighestReturn => serializer.serialize_str("HIGHEST_RETURN"),
            Self::PerformanceScore => serializer.serialize_str("PERFORMANCE_SCORE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for LeaderboardSortBy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "WIN_RATE" => Ok(Self::WinRate),
            "TOTAL_CALLS" => Ok(Self::TotalCalls),
            "AVERAGE_RETURN" => Ok(Self::AverageReturn),
            "HIGHEST_RETURN" => Ok(Self::HighestReturn),
            "PERFORMANCE_SCORE" => Ok(Self::PerformanceScore),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for LeaderboardSortBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WinRate => write!(f, "WIN_RATE"),
            Self::TotalCalls => write!(f, "TOTAL_CALLS"),
            Self::AverageReturn => write!(f, "AVERAGE_RETURN"),
            Self::HighestReturn => write!(f, "HIGHEST_RETURN"),
            Self::PerformanceScore => write!(f, "PERFORMANCE_SCORE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
