pub use crate::prelude::*;

/// The `AUTO` slippage mode. Use it instead of a numeric percentage to select slippage tolerance automatically for the applicable trade side.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SlippageAuto {
    #[serde(rename = "AUTO")]
    Auto,
}
impl fmt::Display for SlippageAuto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Auto => "AUTO",
        };
        write!(f, "{}", s)
    }
}
