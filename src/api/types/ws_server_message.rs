pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum WsServerMessage {
    WsServerControlMessage(WsServerControlMessage),

    WsBroadcastEvent(WsBroadcastEvent),
}

impl WsServerMessage {
    pub fn is_ws_server_control_message(&self) -> bool {
        matches!(self, Self::WsServerControlMessage(_))
    }

    pub fn is_ws_broadcast_event(&self) -> bool {
        matches!(self, Self::WsBroadcastEvent(_))
    }

    pub fn as_ws_server_control_message(&self) -> Option<&WsServerControlMessage> {
        match self {
            Self::WsServerControlMessage(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_server_control_message(self) -> Option<WsServerControlMessage> {
        match self {
            Self::WsServerControlMessage(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_ws_broadcast_event(&self) -> Option<&WsBroadcastEvent> {
        match self {
            Self::WsBroadcastEvent(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ws_broadcast_event(self) -> Option<WsBroadcastEvent> {
        match self {
            Self::WsBroadcastEvent(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for WsServerMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WsServerControlMessage(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::WsBroadcastEvent(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
