pub use crate::prelude::*;

/// Event type. Always `THESIS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsThesisEventMessageEvent {
    #[serde(rename = "THESIS")]
    Thesis,
}
impl fmt::Display for WsThesisEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Thesis => "THESIS",
        };
        write!(f, "{}", s)
    }
}
