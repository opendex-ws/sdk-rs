pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RingsFunnelStepKey {
    Registered,
    Funded,
    SentPrivately,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for RingsFunnelStepKey {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Registered => serializer.serialize_str("registered"),
            Self::Funded => serializer.serialize_str("funded"),
            Self::SentPrivately => serializer.serialize_str("sentPrivately"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for RingsFunnelStepKey {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "registered" => Ok(Self::Registered),
            "funded" => Ok(Self::Funded),
            "sentPrivately" => Ok(Self::SentPrivately),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for RingsFunnelStepKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Registered => write!(f, "registered"),
            Self::Funded => write!(f, "funded"),
            Self::SentPrivately => write!(f, "sentPrivately"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
