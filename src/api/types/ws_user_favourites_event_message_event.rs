pub use crate::prelude::*;

/// Event type. Always `USER_FAVOURITES`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserFavouritesEventMessageEvent {
    #[serde(rename = "USER_FAVOURITES")]
    UserFavourites,
}
impl fmt::Display for WsUserFavouritesEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserFavourites => "USER_FAVOURITES",
        };
        write!(f, "{}", s)
    }
}
