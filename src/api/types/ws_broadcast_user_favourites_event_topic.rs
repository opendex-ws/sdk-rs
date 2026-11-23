pub use crate::prelude::*;

/// Identifies the authenticated user's favourites live-cursor stream. Always `user:favourites`; subscribing requires authentication. `USER_FAVOURITES` frames emit the subscribed window's base topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastUserFavouritesEventTopic {
    #[serde(rename = "user:favourites")]
    UserFavourites,
}
impl fmt::Display for WsBroadcastUserFavouritesEventTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserFavourites => "user:favourites",
        };
        write!(f, "{}", s)
    }
}
