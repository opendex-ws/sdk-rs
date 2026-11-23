pub use crate::prelude::*;

/// The platform the author posts on.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ThesisSourceIdentitySource {
    Pumpfun,
    Fomo,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ThesisSourceIdentitySource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Pumpfun => serializer.serialize_str("PUMPFUN"),
            Self::Fomo => serializer.serialize_str("FOMO"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ThesisSourceIdentitySource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "PUMPFUN" => Ok(Self::Pumpfun),
            "FOMO" => Ok(Self::Fomo),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ThesisSourceIdentitySource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pumpfun => write!(f, "PUMPFUN"),
            Self::Fomo => write!(f, "FOMO"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
