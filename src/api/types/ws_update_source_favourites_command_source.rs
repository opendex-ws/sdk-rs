pub use crate::prelude::*;

/// Replacement data source.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceFavouritesCommandSource {
    #[serde(rename = "favourites")]
    Favourites,
}
impl fmt::Display for WsUpdateSourceFavouritesCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Favourites => "favourites",
        };
        write!(f, "{}", s)
    }
}
