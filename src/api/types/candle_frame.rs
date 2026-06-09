pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CandleFrame {
    OneS,
    FiveS,
    FifteenS,
    ThirtyS,
    One,
    Five,
    Fifteen,
    Thirty,
    Sixty,
    TwoHundredForty,
    ThreeHundredSixty,
    SevenHundredTwenty,
    OneThousandFourHundredForty,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CandleFrame {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::OneS => serializer.serialize_str("1s"),
            Self::FiveS => serializer.serialize_str("5s"),
            Self::FifteenS => serializer.serialize_str("15s"),
            Self::ThirtyS => serializer.serialize_str("30s"),
            Self::One => serializer.serialize_str("1"),
            Self::Five => serializer.serialize_str("5"),
            Self::Fifteen => serializer.serialize_str("15"),
            Self::Thirty => serializer.serialize_str("30"),
            Self::Sixty => serializer.serialize_str("60"),
            Self::TwoHundredForty => serializer.serialize_str("240"),
            Self::ThreeHundredSixty => serializer.serialize_str("360"),
            Self::SevenHundredTwenty => serializer.serialize_str("720"),
            Self::OneThousandFourHundredForty => serializer.serialize_str("1440"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CandleFrame {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "1s" => Ok(Self::OneS),
            "5s" => Ok(Self::FiveS),
            "15s" => Ok(Self::FifteenS),
            "30s" => Ok(Self::ThirtyS),
            "1" => Ok(Self::One),
            "5" => Ok(Self::Five),
            "15" => Ok(Self::Fifteen),
            "30" => Ok(Self::Thirty),
            "60" => Ok(Self::Sixty),
            "240" => Ok(Self::TwoHundredForty),
            "360" => Ok(Self::ThreeHundredSixty),
            "720" => Ok(Self::SevenHundredTwenty),
            "1440" => Ok(Self::OneThousandFourHundredForty),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CandleFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OneS => write!(f, "1s"),
            Self::FiveS => write!(f, "5s"),
            Self::FifteenS => write!(f, "15s"),
            Self::ThirtyS => write!(f, "30s"),
            Self::One => write!(f, "1"),
            Self::Five => write!(f, "5"),
            Self::Fifteen => write!(f, "15"),
            Self::Thirty => write!(f, "30"),
            Self::Sixty => write!(f, "60"),
            Self::TwoHundredForty => write!(f, "240"),
            Self::ThreeHundredSixty => write!(f, "360"),
            Self::SevenHundredTwenty => write!(f, "720"),
            Self::OneThousandFourHundredForty => write!(f, "1440"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
