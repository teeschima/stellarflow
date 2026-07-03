use soroban_sdk::{contracttype, Address, Env};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReversalReason {
    Dispute,
    ComplianceHold,
    MaintainerCorrection,
    MutualAgreement,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReversalState {
    Requested,
    Approved,
    Executed,
    Rejected,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reversal {
    pub reversal_id: u64,
    pub original_tx: u64,
    pub initiated_by: Address,
    pub reason: ReversalReason,
    pub state: ReversalState,
}

#[contracttype]
pub enum DataKey {
    NextReversalId,
    Reversal(u64),
}

fn get_next_reversal_id(env: &Env) -> u64 {
    let id: u64 = env.storage().instance().get(&DataKey::NextReversalId).unwrap_or(0);
    env.storage().instance().set(&DataKey::NextReversalId, &(id + 1));
    id
}

pub fn request_reversal(
    env: &Env,
    initiator: Address,
    original_tx: u64,
    reason: ReversalReason,
) -> u64 {
    initiator.require_auth();
    
    let reversal_id = get_next_reversal_id(env);
    let rev = Reversal {
        reversal_id,
        original_tx,
        initiated_by: initiator,
        reason,
        state: ReversalState::Requested,
    };
    
    env.storage().persistent().set(&DataKey::Reversal(reversal_id), &rev);
    reversal_id
}

// In a full implementation, execute_reversal would fetch the original LedgerEntries 
// for original_tx, reverse the amounts (swap from and to), and call record_transfer.
// For now, we stub it as a documented capability.
pub fn execute_reversal(env: &Env, reversal_id: u64) {
    let mut rev: Reversal = env.storage().persistent().get(&DataKey::Reversal(reversal_id)).unwrap_or_else(|| panic!("Reversal not found"));
    if rev.state != ReversalState::Requested {
        panic!("Invalid state");
    }
    
    // We would look up the original tx here, verifying it hasn't been reversed.
    // For MVP, we just update state.
    rev.state = ReversalState::Executed;
    env.storage().persistent().set(&DataKey::Reversal(reversal_id), &rev);
}
