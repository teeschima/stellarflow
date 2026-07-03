use soroban_sdk::{contracttype, Symbol};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProtocolEvent {
    pub protocol: Symbol, // e.g. Symbol::new(env, "StellarPay")
    pub entity_id: u64,
    pub event_type: Symbol,
    pub timestamp: u64,
}

pub enum ProtocolId {
    StellarPay,
    StreamFlow,
}
