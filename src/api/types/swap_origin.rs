pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SwapOrigin {
    User,
    Strategy,
    Sniper,
    Copycat,
    Defender,
    Autobuytg,
    Autobuy,
    Stoploss,
    Autobuytwitter,
    Autobuydiscord,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SwapOrigin {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::User => serializer.serialize_str("USER"),
            Self::Strategy => serializer.serialize_str("STRATEGY"),
            Self::Sniper => serializer.serialize_str("SNIPER"),
            Self::Copycat => serializer.serialize_str("COPYCAT"),
            Self::Defender => serializer.serialize_str("DEFENDER"),
            Self::Autobuytg => serializer.serialize_str("AUTOBUYTG"),
            Self::Autobuy => serializer.serialize_str("AUTOBUY"),
            Self::Stoploss => serializer.serialize_str("STOPLOSS"),
            Self::Autobuytwitter => serializer.serialize_str("AUTOBUYTWITTER"),
            Self::Autobuydiscord => serializer.serialize_str("AUTOBUYDISCORD"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SwapOrigin {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "USER" => Ok(Self::User),
            "STRATEGY" => Ok(Self::Strategy),
            "SNIPER" => Ok(Self::Sniper),
            "COPYCAT" => Ok(Self::Copycat),
            "DEFENDER" => Ok(Self::Defender),
            "AUTOBUYTG" => Ok(Self::Autobuytg),
            "AUTOBUY" => Ok(Self::Autobuy),
            "STOPLOSS" => Ok(Self::Stoploss),
            "AUTOBUYTWITTER" => Ok(Self::Autobuytwitter),
            "AUTOBUYDISCORD" => Ok(Self::Autobuydiscord),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SwapOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::User => write!(f, "USER"),
            Self::Strategy => write!(f, "STRATEGY"),
            Self::Sniper => write!(f, "SNIPER"),
            Self::Copycat => write!(f, "COPYCAT"),
            Self::Defender => write!(f, "DEFENDER"),
            Self::Autobuytg => write!(f, "AUTOBUYTG"),
            Self::Autobuy => write!(f, "AUTOBUY"),
            Self::Stoploss => write!(f, "STOPLOSS"),
            Self::Autobuytwitter => write!(f, "AUTOBUYTWITTER"),
            Self::Autobuydiscord => write!(f, "AUTOBUYDISCORD"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
