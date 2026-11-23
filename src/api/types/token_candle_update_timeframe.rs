pub use crate::prelude::*;

/// Length of each candle aggregation interval. Each candle's `time` is the Unix timestamp in seconds at the opening of its interval.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TokenCandleUpdateTimeframe {
    OneS,
    FiveS,
    FifteenS,
    ThirtyS,
    OneM,
    FiveM,
    FifteenM,
    ThirtyM,
    OneH,
    FourH,
    SixH,
    TwelveH,
    TwentyFourH,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TokenCandleUpdateTimeframe {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::OneS => serializer.serialize_str("1s"),
            Self::FiveS => serializer.serialize_str("5s"),
            Self::FifteenS => serializer.serialize_str("15s"),
            Self::ThirtyS => serializer.serialize_str("30s"),
            Self::OneM => serializer.serialize_str("1m"),
            Self::FiveM => serializer.serialize_str("5m"),
            Self::FifteenM => serializer.serialize_str("15m"),
            Self::ThirtyM => serializer.serialize_str("30m"),
            Self::OneH => serializer.serialize_str("1h"),
            Self::FourH => serializer.serialize_str("4h"),
            Self::SixH => serializer.serialize_str("6h"),
            Self::TwelveH => serializer.serialize_str("12h"),
            Self::TwentyFourH => serializer.serialize_str("24h"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TokenCandleUpdateTimeframe {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "1s" => Ok(Self::OneS),
            "5s" => Ok(Self::FiveS),
            "15s" => Ok(Self::FifteenS),
            "30s" => Ok(Self::ThirtyS),
            "1m" => Ok(Self::OneM),
            "5m" => Ok(Self::FiveM),
            "15m" => Ok(Self::FifteenM),
            "30m" => Ok(Self::ThirtyM),
            "1h" => Ok(Self::OneH),
            "4h" => Ok(Self::FourH),
            "6h" => Ok(Self::SixH),
            "12h" => Ok(Self::TwelveH),
            "24h" => Ok(Self::TwentyFourH),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TokenCandleUpdateTimeframe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OneS => write!(f, "1s"),
            Self::FiveS => write!(f, "5s"),
            Self::FifteenS => write!(f, "15s"),
            Self::ThirtyS => write!(f, "30s"),
            Self::OneM => write!(f, "1m"),
            Self::FiveM => write!(f, "5m"),
            Self::FifteenM => write!(f, "15m"),
            Self::ThirtyM => write!(f, "30m"),
            Self::OneH => write!(f, "1h"),
            Self::FourH => write!(f, "4h"),
            Self::SixH => write!(f, "6h"),
            Self::TwelveH => write!(f, "12h"),
            Self::TwentyFourH => write!(f, "24h"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
