pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CustomSignalGeneratedRequestSchemaType {
    #[serde(rename = "object")]
    Object,
}
impl fmt::Display for CustomSignalGeneratedRequestSchemaType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Object => "object",
        };
        write!(f, "{}", s)
    }
}
