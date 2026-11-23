pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum GetCallersFeedRequestChainsItem {
    #[serde(rename = "SOL")]
    Sol,
}
impl fmt::Display for GetCallersFeedRequestChainsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Sol => "SOL",
        };
        write!(f, "{}", s)
    }
}
