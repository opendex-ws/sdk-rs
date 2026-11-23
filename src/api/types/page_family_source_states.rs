pub use crate::prelude::*;

/// Resolved descriptors for the `all`, `callers`, Telegram (`tg`), saved-list (`lists`), and tracked-wallet (`wallets`) source families used by a composite page subscription. A family is absent when no usable descriptor is available; treat an omitted entry and a returned `null` the same way.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PageFamilySourceStates {
    /// Descriptor for the aggregate source covering all items in the page family. The entry is omitted, or is `null` when present, if no descriptor is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<PageSourceDescriptor>,
    /// Descriptor for the callers source family, covering caller-based items. The entry is omitted, or is `null` when present, if no descriptor is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callers: Option<PageSourceDescriptor>,
    /// Descriptor for the user-lists source family. The entry is omitted, or is `null` when present, if no descriptor is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lists: Option<PageSourceDescriptor>,
    /// Descriptor for the Telegram source family. The entry is omitted, or is `null` when present, if no descriptor is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg: Option<PageSourceDescriptor>,
    /// Descriptor for the wallet-based source family. The entry is omitted, or is `null` when present, if no descriptor is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<PageSourceDescriptor>,
}

impl PageFamilySourceStates {
    pub fn builder() -> PageFamilySourceStatesBuilder {
        <PageFamilySourceStatesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PageFamilySourceStatesBuilder {
    all: Option<PageSourceDescriptor>,
    callers: Option<PageSourceDescriptor>,
    lists: Option<PageSourceDescriptor>,
    tg: Option<PageSourceDescriptor>,
    wallets: Option<PageSourceDescriptor>,
}

impl PageFamilySourceStatesBuilder {
    pub fn all(mut self, value: PageSourceDescriptor) -> Self {
        self.all = Some(value);
        self
    }

    pub fn callers(mut self, value: PageSourceDescriptor) -> Self {
        self.callers = Some(value);
        self
    }

    pub fn lists(mut self, value: PageSourceDescriptor) -> Self {
        self.lists = Some(value);
        self
    }

    pub fn tg(mut self, value: PageSourceDescriptor) -> Self {
        self.tg = Some(value);
        self
    }

    pub fn wallets(mut self, value: PageSourceDescriptor) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PageFamilySourceStates`].
    pub fn build(self) -> Result<PageFamilySourceStates, BuildError> {
        Ok(PageFamilySourceStates {
            all: self.all,
            callers: self.callers,
            lists: self.lists,
            tg: self.tg,
            wallets: self.wallets,
        })
    }
}
