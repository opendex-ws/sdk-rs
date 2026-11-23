pub use crate::prelude::*;

/// Authenticated user's favourites topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserFavouritesEventMessageTopic {
    #[serde(rename = "user:favourites")]
    UserFavourites,
}
impl fmt::Display for WsUserFavouritesEventMessageTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserFavourites => "user:favourites",
        };
        write!(f, "{}", s)
    }
}
