pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CustomSignalBooleanFieldType {
    #[serde(rename = "boolean")]
    Boolean,
}
impl fmt::Display for CustomSignalBooleanFieldType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Boolean => "boolean",
        };
        write!(f, "{}", s)
    }
}
