pub use crate::prelude::*;

/// The action this result reports. Always `BUY`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum BuyCreatedDetailAction {
    #[serde(rename = "BUY")]
    Buy,
}
impl fmt::Display for BuyCreatedDetailAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Buy => "BUY",
        };
        write!(f, "{}", s)
    }
}
