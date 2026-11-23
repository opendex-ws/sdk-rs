pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CustomSignalEnumFieldType {
    #[serde(rename = "enum")]
    Enum,
}
impl fmt::Display for CustomSignalEnumFieldType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Enum => "enum",
        };
        write!(f, "{}", s)
    }
}
