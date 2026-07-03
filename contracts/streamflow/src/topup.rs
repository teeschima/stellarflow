use soroban_sdk::{Address, Env};
use crate::types::{Stream, StreamState};
use crate::streams::DataKey;

pub fn topup_stream(env: &Env, sender: Address, stream_id: u64, additional_deposit: i128) {
    sender.require_auth();
    let mut stream: Stream = env.storage().persistent().get(&DataKey::Stream(stream_id)).unwrap_or_else(|| panic!("Stream not found"));
    
    if additional_deposit <= 0 {
        panic!("Invalid deposit");
    }
    
    stream.deposited = stream.deposited.checked_add(additional_deposit).unwrap();
    let remaining = stream.deposited.checked_sub(stream.withdrawn).unwrap();
    let duration = (remaining / stream.rate_per_second) as u64;
    
    let current_time = env.ledger().timestamp();
    let effective_start = core::cmp::max(current_time, stream.start_time);
    stream.end_time = effective_start + duration;
    
    env.storage().persistent().set(&DataKey::Stream(stream_id), &stream);
}
