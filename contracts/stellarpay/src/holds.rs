use soroban_sdk::{contracttype, Address, BytesN, Env, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HoldState {
    Active,
    Captured,
    Released,
    Expired,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hold {
    pub hold_id: u64,
    pub account: Address,
    pub asset: Address,
    pub amount: i128,
    pub state: HoldState,
    pub expires_at: u64,
    pub reason: BytesN<32>,
}

#[contracttype]
pub enum DataKey {
    NextHoldId,
    Hold(u64),
    AccountHolds(Address),
    TotalHeld(Address, Address), // (account, asset)
}

fn get_next_hold_id(env: &Env) -> u64 {
    let id: u64 = env.storage().instance().get(&DataKey::NextHoldId).unwrap_or(0);
    env.storage().instance().set(&DataKey::NextHoldId, &(id + 1));
    id
}

pub fn get_total_held(env: &Env, account: Address, asset: Address) -> i128 {
    env.storage().persistent().get(&DataKey::TotalHeld(account, asset)).unwrap_or(0)
}

fn set_total_held(env: &Env, account: Address, asset: Address, amount: i128) {
    env.storage().persistent().set(&DataKey::TotalHeld(account, asset), &amount);
}

pub fn create_hold(
    env: &Env,
    account: Address,
    asset: Address,
    amount: i128,
    expires_at: u64,
    reason: BytesN<32>,
) -> u64 {
    account.require_auth();
    if amount <= 0 {
        panic!("Amount must be positive");
    }
    
    // Check available balance (assumes ledger::get_balance is accessible)
    let balance = crate::ledger::get_balance(env, account.clone(), asset.clone());
    let held = get_total_held(env, account.clone(), asset.clone());
    if balance.checked_sub(held).unwrap_or(0) < amount {
        panic!("Insufficient available balance for hold");
    }
    
    let hold_id = get_next_hold_id(env);
    let hold = Hold {
        hold_id,
        account: account.clone(),
        asset: asset.clone(),
        amount,
        state: HoldState::Active,
        expires_at,
        reason,
    };
    
    env.storage().persistent().set(&DataKey::Hold(hold_id), &hold);
    
    let new_held = held.checked_add(amount).unwrap();
    set_total_held(env, account.clone(), asset.clone(), new_held);
    
    let key = DataKey::AccountHolds(account);
    let mut holds: Vec<u64> = env.storage().persistent().get(&key).unwrap_or_else(|| Vec::new(env));
    holds.push_back(hold_id);
    env.storage().persistent().set(&key, &holds);
    
    hold_id
}

pub fn release_hold(env: &Env, hold_id: u64) {
    let mut hold: Hold = env.storage().persistent().get(&DataKey::Hold(hold_id)).unwrap_or_else(|| panic!("Hold not found"));
    if hold.state != HoldState::Active {
        panic!("Hold is not active");
    }
    
    hold.state = HoldState::Released;
    env.storage().persistent().set(&DataKey::Hold(hold_id), &hold);
    
    let held = get_total_held(env, hold.account.clone(), hold.asset.clone());
    let new_held = held.checked_sub(hold.amount).unwrap();
    set_total_held(env, hold.account.clone(), hold.asset.clone(), new_held);
}

pub fn capture_hold(env: &Env, hold_id: u64, capture_amount: i128, to: Address) {
    let mut hold: Hold = env.storage().persistent().get(&DataKey::Hold(hold_id)).unwrap_or_else(|| panic!("Hold not found"));
    if hold.state != HoldState::Active {
        panic!("Hold is not active");
    }
    if capture_amount <= 0 || capture_amount > hold.amount {
        panic!("Invalid capture amount");
    }
    
    // Transfer funds
    crate::ledger::record_transfer(env, hold.account.clone(), to, hold.asset.clone(), capture_amount);
    
    hold.state = HoldState::Captured; // Even partial captures close the hold and release remainder
    env.storage().persistent().set(&DataKey::Hold(hold_id), &hold);
    
    let held = get_total_held(env, hold.account.clone(), hold.asset.clone());
    let new_held = held.checked_sub(hold.amount).unwrap();
    set_total_held(env, hold.account.clone(), hold.asset.clone(), new_held);
}

pub fn expire_holds(env: &Env, hold_ids: Vec<u64>) {
    let current_time = env.ledger().timestamp();
    for hold_id in hold_ids.iter() {
        let mut hold: Hold = env.storage().persistent().get(&DataKey::Hold(hold_id)).unwrap_or_else(|| panic!("Hold not found"));
        if hold.state == HoldState::Active && current_time >= hold.expires_at {
            hold.state = HoldState::Expired;
            env.storage().persistent().set(&DataKey::Hold(hold_id), &hold);
            
            let held = get_total_held(env, hold.account.clone(), hold.asset.clone());
            let new_held = held.checked_sub(hold.amount).unwrap();
            set_total_held(env, hold.account.clone(), hold.asset.clone(), new_held);
        }
    }
}
