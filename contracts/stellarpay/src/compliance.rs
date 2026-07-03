use soroban_sdk::{contracttype, Address, Env};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ComplianceError {
    SanctionedAddress,
    VelocityLimitExceeded,
    TierLimitExceeded,
    UnsupportedJurisdiction,
}

pub trait ComplianceCheck {
    fn check_transfer(env: &Env, from: &Address, to: &Address, asset: &Address, amount: i128) -> Result<(), ComplianceError>;
}

pub struct DefaultCompliance;

impl ComplianceCheck for DefaultCompliance {
    fn check_transfer(_env: &Env, _from: &Address, _to: &Address, _asset: &Address, _amount: i128) -> Result<(), ComplianceError> {
        // Basic placeholder for Wave milestone
        Ok(())
    }
}
