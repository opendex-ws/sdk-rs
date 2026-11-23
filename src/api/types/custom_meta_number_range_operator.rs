pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CustomMetaNumberRangeOperator {
    #[serde(rename = "itemBetween")]
    ItemBetween,
}
impl fmt::Display for CustomMetaNumberRangeOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ItemBetween => "itemBetween",
        };
        write!(f, "{}", s)
    }
}
