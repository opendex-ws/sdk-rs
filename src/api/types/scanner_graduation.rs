pub use crate::prelude::*;

/// Controls whether the scanner includes graduated tokens: `all` includes all tokens, `onlyGraduated` includes only graduated tokens, and `ignoreGraduated` excludes graduated tokens.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ScannerGraduation {
    All,
    OnlyGraduated,
    IgnoreGraduated,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ScannerGraduation {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::All => serializer.serialize_str("all"),
            Self::OnlyGraduated => serializer.serialize_str("onlyGraduated"),
            Self::IgnoreGraduated => serializer.serialize_str("ignoreGraduated"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ScannerGraduation {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "all" => Ok(Self::All),
            "onlyGraduated" => Ok(Self::OnlyGraduated),
            "ignoreGraduated" => Ok(Self::IgnoreGraduated),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ScannerGraduation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::All => write!(f, "all"),
            Self::OnlyGraduated => write!(f, "onlyGraduated"),
            Self::IgnoreGraduated => write!(f, "ignoreGraduated"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
