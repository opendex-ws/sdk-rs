pub use crate::prelude::*;

/// The WebSocket topic to subscribe to; must be `user:favourites`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeUserFavouritesCommandTopic {
    #[serde(rename = "user:favourites")]
    UserFavourites,
}
impl fmt::Display for WsSubscribeUserFavouritesCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserFavourites => "user:favourites",
        };
        write!(f, "{}", s)
    }
}
