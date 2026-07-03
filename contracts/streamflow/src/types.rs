use soroban_sdk::{contracttype, Address, Env};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StreamState {
    Active,
    Paused,
    Cancelled,
    Completed,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stream {
    pub stream_id: u64,
    pub sender: Address,
    pub recipient: Address,
    pub asset: Address,
    pub deposited: i128,
    pub withdrawn: i128,
    pub rate_per_second: i128,
    pub start_time: u64,
    pub end_time: u64,
    pub cancelable: bool,
    pub pausable: bool,
    pub state: StreamState,
}
