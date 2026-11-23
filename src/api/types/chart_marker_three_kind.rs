pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ChartMarkerThreeKind {
    #[serde(rename = "CALL")]
    Call,
}
impl fmt::Display for ChartMarkerThreeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Call => "CALL",
        };
        write!(f, "{}", s)
    }
}
