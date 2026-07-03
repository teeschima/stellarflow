use soroban_sdk::{contracttype, Address, Env};
use crate::types::{Stream, StreamState};
use crate::rate::withdrawable_amount;

#[contracttype]
pub enum DataKey {
    NextStreamId,
    Stream(u64),
}

fn get_next_stream_id(env: &Env) -> u64 {
    let id: u64 = env.storage().instance().get(&DataKey::NextStreamId).unwrap_or(0);
    env.storage().instance().set(&DataKey::NextStreamId, &(id + 1));
    id
}

pub fn create_stream(
    env: &Env,
    sender: Address,
    recipient: Address,
    asset: Address,
    deposited: i128,
    rate_per_second: i128,
    cancelable: bool,
    pausable: bool,
) -> u64 {
    sender.require_auth();
    if deposited <= 0 || rate_per_second <= 0 {
        panic!("Invalid deposit or rate");
    }
    
    let start_time = env.ledger().timestamp();
    let duration = (deposited / rate_per_second) as u64;
    let end_time = start_time + duration;
    
    let stream_id = get_next_stream_id(env);
    let stream = Stream {
        stream_id,
        sender,
        recipient,
        asset,
        deposited,
        withdrawn: 0,
        rate_per_second,
        start_time,
        end_time,
        cancelable,
        pausable,
        state: StreamState::Active,
    };
    
    env.storage().persistent().set(&DataKey::Stream(stream_id), &stream);
    stream_id
}

pub fn withdraw(env: &Env, recipient: Address, stream_id: u64, amount: i128) {
    recipient.require_auth();
    let mut stream: Stream = env.storage().persistent().get(&DataKey::Stream(stream_id)).unwrap_or_else(|| panic!("Stream not found"));
    
    if stream.recipient != recipient {
        panic!("Not the recipient");
    }
    
    if stream.state != StreamState::Active && stream.state != StreamState::Paused && stream.state != StreamState::Completed {
        panic!("Stream not active");
    }
    
    let current_time = env.ledger().timestamp();
    let available = withdrawable_amount(&stream, current_time);
    
    if amount <= 0 || amount > available {
        panic!("Invalid withdrawal amount");
    }
    
    stream.withdrawn = stream.withdrawn.checked_add(amount).unwrap();
    
    if stream.withdrawn >= stream.deposited {
        stream.state = StreamState::Completed;
    }
    
    env.storage().persistent().set(&DataKey::Stream(stream_id), &stream);
}

pub fn cancel_stream(env: &Env, sender: Address, stream_id: u64) {
    sender.require_auth();
    let mut stream: Stream = env.storage().persistent().get(&DataKey::Stream(stream_id)).unwrap_or_else(|| panic!("Stream not found"));
    
    if stream.sender != sender {
        panic!("Not the sender");
    }
    
    if !stream.cancelable {
        panic!("Stream is not cancelable");
    }
    if stream.state != StreamState::Active && stream.state != StreamState::Paused {
        panic!("Stream cannot be cancelled in current state");
    }
    
    let current_time = env.ledger().timestamp();
    let accrued = withdrawable_amount(&stream, current_time);
    
    stream.withdrawn = stream.withdrawn.checked_add(accrued).unwrap();
    stream.deposited = stream.withdrawn; 
    stream.end_time = current_time;
    stream.state = StreamState::Cancelled;
    
    env.storage().persistent().set(&DataKey::Stream(stream_id), &stream);
}
