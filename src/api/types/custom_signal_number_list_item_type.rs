pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CustomSignalNumberListItemType {
    #[serde(rename = "number")]
    Number,
}
impl fmt::Display for CustomSignalNumberListItemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Number => "number",
        };
        write!(f, "{}", s)
    }
}
