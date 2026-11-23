pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CustomSignalGeneratedStringListSchemaType {
    #[serde(rename = "array")]
    Array,
}
impl fmt::Display for CustomSignalGeneratedStringListSchemaType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Array => "array",
        };
        write!(f, "{}", s)
    }
}
