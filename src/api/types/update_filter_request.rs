pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateFilterRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwarded: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub senders: Option<Vec<SenderEntry>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topics: Option<Vec<TopicEntry>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub users: Option<bool>,
}

impl UpdateFilterRequest {
    pub fn builder() -> UpdateFilterRequestBuilder {
        <UpdateFilterRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateFilterRequestBuilder {
    admin: Option<bool>,
    bot: Option<bool>,
    forwarded: Option<bool>,
    pinned: Option<bool>,
    reply: Option<bool>,
    senders: Option<Vec<SenderEntry>>,
    topics: Option<Vec<TopicEntry>>,
    users: Option<bool>,
}

impl UpdateFilterRequestBuilder {
    pub fn admin(mut self, value: bool) -> Self {
        self.admin = Some(value);
        self
    }

    pub fn bot(mut self, value: bool) -> Self {
        self.bot = Some(value);
        self
    }

    pub fn forwarded(mut self, value: bool) -> Self {
        self.forwarded = Some(value);
        self
    }

    pub fn pinned(mut self, value: bool) -> Self {
        self.pinned = Some(value);
        self
    }

    pub fn reply(mut self, value: bool) -> Self {
        self.reply = Some(value);
        self
    }

    pub fn senders(mut self, value: Vec<SenderEntry>) -> Self {
        self.senders = Some(value);
        self
    }

    pub fn topics(mut self, value: Vec<TopicEntry>) -> Self {
        self.topics = Some(value);
        self
    }

    pub fn users(mut self, value: bool) -> Self {
        self.users = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateFilterRequest`].
    pub fn build(self) -> Result<UpdateFilterRequest, BuildError> {
        Ok(UpdateFilterRequest {
            admin: self.admin,
            bot: self.bot,
            forwarded: self.forwarded,
            pinned: self.pinned,
            reply: self.reply,
            senders: self.senders,
            topics: self.topics,
            users: self.users,
        })
    }
}
