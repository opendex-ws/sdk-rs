pub use crate::prelude::*;

/// What the receipt says about this thesis. `STAGED_HOLD` is a never-sold bag
/// on a bundled coin (`bundlerPercent >= 40`, buy volume at least $100).
/// Missing bundler data is never staged.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ProfileReceiptVerdict {
    NeverBought,
    CleanHold,
    Dumped,
    StagedHold,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ProfileReceiptVerdict {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::NeverBought => serializer.serialize_str("NEVER_BOUGHT"),
            Self::CleanHold => serializer.serialize_str("CLEAN_HOLD"),
            Self::Dumped => serializer.serialize_str("DUMPED"),
            Self::StagedHold => serializer.serialize_str("STAGED_HOLD"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ProfileReceiptVerdict {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "NEVER_BOUGHT" => Ok(Self::NeverBought),
            "CLEAN_HOLD" => Ok(Self::CleanHold),
            "DUMPED" => Ok(Self::Dumped),
            "STAGED_HOLD" => Ok(Self::StagedHold),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ProfileReceiptVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NeverBought => write!(f, "NEVER_BOUGHT"),
            Self::CleanHold => write!(f, "CLEAN_HOLD"),
            Self::Dumped => write!(f, "DUMPED"),
            Self::StagedHold => write!(f, "STAGED_HOLD"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
