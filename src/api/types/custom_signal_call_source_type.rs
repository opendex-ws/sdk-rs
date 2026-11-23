pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CustomSignalCallSourceType {
    #[serde(rename = "INTEGRATION")]
    Integration,
}
impl fmt::Display for CustomSignalCallSourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Integration => "INTEGRATION",
        };
        write!(f, "{}", s)
    }
}
