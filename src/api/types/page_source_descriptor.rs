pub use crate::prelude::*;

/// Describes a page data source by its topic, kind, ownership, and, when applicable, subscription-window state.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PageSourceDescriptor {
    /// Identifies whether this source is a topic source (topic) or a subscribed-window source (window).
    pub kind: PageSourceKind,
    /// Indicates whether the source belongs to the parent page (parent) or is shared (shared).
    pub ownership: PageSourceOwnership,
    /// Identifies the topic associated with this page source and can be used to correlate the source with its updates.
    pub topic: String,
    /// Provides subscription-window state for a window source, including its ID, fixed or live mode, and, when available, its start and end cursors and scanner view. It is omitted when the source has no window state, rather than serialized as `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<SubscribedWindow>,
}

impl PageSourceDescriptor {
    pub fn builder() -> PageSourceDescriptorBuilder {
        <PageSourceDescriptorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PageSourceDescriptorBuilder {
    kind: Option<PageSourceKind>,
    ownership: Option<PageSourceOwnership>,
    topic: Option<String>,
    window: Option<SubscribedWindow>,
}

impl PageSourceDescriptorBuilder {
    pub fn kind(mut self, value: PageSourceKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn ownership(mut self, value: PageSourceOwnership) -> Self {
        self.ownership = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn window(mut self, value: SubscribedWindow) -> Self {
        self.window = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PageSourceDescriptor`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](PageSourceDescriptorBuilder::kind)
    /// - [`ownership`](PageSourceDescriptorBuilder::ownership)
    /// - [`topic`](PageSourceDescriptorBuilder::topic)
    pub fn build(self) -> Result<PageSourceDescriptor, BuildError> {
        Ok(PageSourceDescriptor {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            ownership: self
                .ownership
                .ok_or_else(|| BuildError::missing_field("ownership"))?,
            topic: self
                .topic
                .ok_or_else(|| BuildError::missing_field("topic"))?,
            window: self.window,
        })
    }
}
