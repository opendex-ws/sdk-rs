pub use crate::prelude::*;

/// Launchpad metadata for bonding-curve migration status and, when applicable, Pump.fun classifications and cashback.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenMarketLaunchPad {
    /// How far the token has moved along its bonding curve, and where it migrated to once complete.
    #[serde(rename = "bondingCurve")]
    pub bonding_curve: TokenMarketBondingCurve,
    /// Pump.fun metadata, covering Mayhem and Agent status and the cashback rate. `null` when the token is neither and earns no cashback.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pumpfun: Option<TokenMarketPumpfun>,
}

impl TokenMarketLaunchPad {
    pub fn builder() -> TokenMarketLaunchPadBuilder {
        <TokenMarketLaunchPadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketLaunchPadBuilder {
    bonding_curve: Option<TokenMarketBondingCurve>,
    pumpfun: Option<TokenMarketPumpfun>,
}

impl TokenMarketLaunchPadBuilder {
    pub fn bonding_curve(mut self, value: TokenMarketBondingCurve) -> Self {
        self.bonding_curve = Some(value);
        self
    }

    pub fn pumpfun(mut self, value: TokenMarketPumpfun) -> Self {
        self.pumpfun = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketLaunchPad`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bonding_curve`](TokenMarketLaunchPadBuilder::bonding_curve)
    pub fn build(self) -> Result<TokenMarketLaunchPad, BuildError> {
        Ok(TokenMarketLaunchPad {
            bonding_curve: self
                .bonding_curve
                .ok_or_else(|| BuildError::missing_field("bonding_curve"))?,
            pumpfun: self.pumpfun,
        })
    }
}
