pub use crate::prelude::*;

/// WebSocket JSON command that subscribes an authenticated connection to live referral commission summary updates.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeReferralCommissionsSummaryCommand {
    /// Optional client-provided correlation identifier. When supplied, the server echoes it in the subscription acknowledgement or subscription error.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Send exactly `referral:commissions_summary`. This authenticated topic provides live referral commission summary updates.
    pub topic: WsSubscribeReferralCommissionsSummaryCommandTopic,
    /// Must be `subscribe`.
    pub r#type: WsSubscribeReferralCommissionsSummaryCommandType,
}

impl WsSubscribeReferralCommissionsSummaryCommand {
    pub fn builder() -> WsSubscribeReferralCommissionsSummaryCommandBuilder {
        <WsSubscribeReferralCommissionsSummaryCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeReferralCommissionsSummaryCommandBuilder {
    request_id: Option<String>,
    topic: Option<WsSubscribeReferralCommissionsSummaryCommandTopic>,
    r#type: Option<WsSubscribeReferralCommissionsSummaryCommandType>,
}

impl WsSubscribeReferralCommissionsSummaryCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeReferralCommissionsSummaryCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeReferralCommissionsSummaryCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeReferralCommissionsSummaryCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeReferralCommissionsSummaryCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeReferralCommissionsSummaryCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeReferralCommissionsSummaryCommand, BuildError> {
        Ok(WsSubscribeReferralCommissionsSummaryCommand {
            request_id: self.request_id,
            topic: self
                .topic
                .ok_or_else(|| BuildError::missing_field("topic"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
