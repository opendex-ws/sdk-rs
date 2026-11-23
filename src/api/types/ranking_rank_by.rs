pub use crate::prelude::*;

/// Metric used to rank watchlist sources. Defaults to `performanceScore` when omitted. Accepted values are `performanceScore`, `winRatePct`, `totalCalls`, `averageMultiplier`, and `highestMultiplier`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RankingRankBy {
    PerformanceScore,
    WinRatePct,
    TotalCalls,
    AverageMultiplier,
    HighestMultiplier,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for RankingRankBy {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::PerformanceScore => serializer.serialize_str("performanceScore"),
            Self::WinRatePct => serializer.serialize_str("winRatePct"),
            Self::TotalCalls => serializer.serialize_str("totalCalls"),
            Self::AverageMultiplier => serializer.serialize_str("averageMultiplier"),
            Self::HighestMultiplier => serializer.serialize_str("highestMultiplier"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for RankingRankBy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "performanceScore" => Ok(Self::PerformanceScore),
            "winRatePct" => Ok(Self::WinRatePct),
            "totalCalls" => Ok(Self::TotalCalls),
            "averageMultiplier" => Ok(Self::AverageMultiplier),
            "highestMultiplier" => Ok(Self::HighestMultiplier),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for RankingRankBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PerformanceScore => write!(f, "performanceScore"),
            Self::WinRatePct => write!(f, "winRatePct"),
            Self::TotalCalls => write!(f, "totalCalls"),
            Self::AverageMultiplier => write!(f, "averageMultiplier"),
            Self::HighestMultiplier => write!(f, "highestMultiplier"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
