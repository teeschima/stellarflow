use soroban_sdk::{Address, Env};
use crate::types::{Stream, StreamState};
use crate::streams::DataKey;

pub fn pause_stream(env: &Env, sender: Address, stream_id: u64) {
    sender.require_auth();
    let mut stream: Stream = env.storage().persistent().get(&DataKey::Stream(stream_id)).unwrap_or_else(|| panic!("Stream not found"));
    
    if stream.sender != sender {
        panic!("Not the sender");
    }
    if !stream.pausable {
        panic!("Stream not pausable");
    }
    if stream.state != StreamState::Active {
        panic!("Can only pause active streams");
    }
    
    stream.state = StreamState::Paused;
    env.storage().persistent().set(&DataKey::Stream(stream_id), &stream);
}

pub fn resume_stream(env: &Env, sender: Address, stream_id: u64) {
    sender.require_auth();
    let mut stream: Stream = env.storage().persistent().get(&DataKey::Stream(stream_id)).unwrap_or_else(|| panic!("Stream not found"));
    
    if stream.sender != sender {
        panic!("Not the sender");
    }
    if stream.state != StreamState::Paused {
        panic!("Stream is not paused");
    }
    
    stream.state = StreamState::Active;
    env.storage().persistent().set(&DataKey::Stream(stream_id), &stream);
}
