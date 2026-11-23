pub use crate::prelude::*;

/// Category of token update emitted by WebSocket token-event topics: `Price`, `Stats`, `Swaps`, `Holders`, `TopTraders`, or `Migration`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TokenEventType {
    Price,
    Stats,
    Swaps,
    Holders,
    TopTraders,
    Migration,
    ChartMarkers,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TokenEventType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Price => serializer.serialize_str("Price"),
            Self::Stats => serializer.serialize_str("Stats"),
            Self::Swaps => serializer.serialize_str("Swaps"),
            Self::Holders => serializer.serialize_str("Holders"),
            Self::TopTraders => serializer.serialize_str("TopTraders"),
            Self::Migration => serializer.serialize_str("Migration"),
            Self::ChartMarkers => serializer.serialize_str("ChartMarkers"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TokenEventType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "Price" => Ok(Self::Price),
            "Stats" => Ok(Self::Stats),
            "Swaps" => Ok(Self::Swaps),
            "Holders" => Ok(Self::Holders),
            "TopTraders" => Ok(Self::TopTraders),
            "Migration" => Ok(Self::Migration),
            "ChartMarkers" => Ok(Self::ChartMarkers),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TokenEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Price => write!(f, "Price"),
            Self::Stats => write!(f, "Stats"),
            Self::Swaps => write!(f, "Swaps"),
            Self::Holders => write!(f, "Holders"),
            Self::TopTraders => write!(f, "TopTraders"),
            Self::Migration => write!(f, "Migration"),
            Self::ChartMarkers => write!(f, "ChartMarkers"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
