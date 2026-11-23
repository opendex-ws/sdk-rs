pub use crate::prelude::*;

/// A Twitter community built around the token.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SocialCommunity {
    /// Who is allowed to see the community.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<String>,
    /// Banner image for the community.
    #[serde(rename = "bannerUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner_url: Option<String>,
    /// Profile of the member who created the community.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator: Option<SocialProfile>,
    /// Description of the community.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Twitter's own identifier for the community.
    pub id: String,
    /// How members are allowed to join.
    #[serde(rename = "joinPolicy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join_policy: Option<String>,
    /// How many members the community has.
    #[serde(rename = "memberCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_count: Option<i64>,
    /// A sample of member profiles, not the full membership.
    #[serde(rename = "memberPreview")]
    pub member_preview: Vec<SocialProfile>,
    /// Name of the community.
    pub name: String,
}

impl SocialCommunity {
    pub fn builder() -> SocialCommunityBuilder {
        <SocialCommunityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SocialCommunityBuilder {
    access: Option<String>,
    banner_url: Option<String>,
    creator: Option<SocialProfile>,
    description: Option<String>,
    id: Option<String>,
    join_policy: Option<String>,
    member_count: Option<i64>,
    member_preview: Option<Vec<SocialProfile>>,
    name: Option<String>,
}

impl SocialCommunityBuilder {
    pub fn access(mut self, value: impl Into<String>) -> Self {
        self.access = Some(value.into());
        self
    }

    pub fn banner_url(mut self, value: impl Into<String>) -> Self {
        self.banner_url = Some(value.into());
        self
    }

    pub fn creator(mut self, value: SocialProfile) -> Self {
        self.creator = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn join_policy(mut self, value: impl Into<String>) -> Self {
        self.join_policy = Some(value.into());
        self
    }

    pub fn member_count(mut self, value: i64) -> Self {
        self.member_count = Some(value);
        self
    }

    pub fn member_preview(mut self, value: Vec<SocialProfile>) -> Self {
        self.member_preview = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SocialCommunity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](SocialCommunityBuilder::id)
    /// - [`member_preview`](SocialCommunityBuilder::member_preview)
    /// - [`name`](SocialCommunityBuilder::name)
    pub fn build(self) -> Result<SocialCommunity, BuildError> {
        Ok(SocialCommunity {
            access: self.access,
            banner_url: self.banner_url,
            creator: self.creator,
            description: self.description,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            join_policy: self.join_policy,
            member_count: self.member_count,
            member_preview: self
                .member_preview
                .ok_or_else(|| BuildError::missing_field("member_preview"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
