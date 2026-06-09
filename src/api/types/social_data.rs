pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct SocialData(pub HashMap<String, serde_json::Value>);
