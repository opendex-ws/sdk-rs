pub use crate::prelude::*;

/// Always `USER_FAVOURITES` for this broadcast frame.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastUserFavouritesEventEvent {
    #[serde(rename = "USER_FAVOURITES")]
    UserFavourites,
}
impl fmt::Display for WsBroadcastUserFavouritesEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserFavourites => "USER_FAVOURITES",
        };
        write!(f, "{}", s)
    }
}
