pub use crate::prelude::*;

/// Response containing the sender entries returned for the requested chat or enabled Telegram chats.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgSendersResponse {
    /// Senders for the request. Neither form is paginated; the account-wide form returns distinct senders and can be filtered by name.
    pub senders: Vec<TgSenderEntry>,
}

impl TgSendersResponse {
    pub fn builder() -> TgSendersResponseBuilder {
        <TgSendersResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgSendersResponseBuilder {
    senders: Option<Vec<TgSenderEntry>>,
}

impl TgSendersResponseBuilder {
    pub fn senders(mut self, value: Vec<TgSenderEntry>) -> Self {
        self.senders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TgSendersResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`senders`](TgSendersResponseBuilder::senders)
    pub fn build(self) -> Result<TgSendersResponse, BuildError> {
        Ok(TgSendersResponse {
            senders: self
                .senders
                .ok_or_else(|| BuildError::missing_field("senders"))?,
        })
    }
}
