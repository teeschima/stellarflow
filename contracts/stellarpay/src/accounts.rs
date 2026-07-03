use soroban_sdk::{contracttype, Address, BytesN, Env};
use shared::roles::{require_role, Role};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AccountState {
    Active,
    Frozen,      // compliance-triggered, blocks outgoing only
    Closed,      // terminal, blocks all
    PendingKYC,  // can receive, cannot send above micro-limit
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Account {
    pub owner: Address,
    pub state: AccountState,
    pub compliance_tier: u32,
    pub created_at: u64,
    pub metadata_hash: BytesN<32>,
}

#[contracttype]
pub enum DataKey {
    Account(Address),
}

pub fn open_account(
    env: &Env,
    owner: Address,
    metadata_hash: BytesN<32>,
    initial_tier: u32,
) {
    owner.require_auth();

    let key = DataKey::Account(owner.clone());
    if env.storage().persistent().has(&key) {
        panic!("Account already exists");
    }

    let account = Account {
        owner: owner.clone(),
        state: AccountState::PendingKYC, // Default to PendingKYC
        compliance_tier: initial_tier,
        created_at: env.ledger().timestamp(),
        metadata_hash,
    };

    env.storage().persistent().set(&key, &account);
}

pub fn get_account(env: &Env, owner: Address) -> Account {
    let key = DataKey::Account(owner);
    env.storage().persistent().get(&key).unwrap_or_else(|| panic!("Account not found"))
}

pub fn update_account_state(
    env: &Env,
    compliance_admin: Address,
    owner: Address,
    new_state: AccountState,
) {
    require_role(env, Role::Compliance, compliance_admin);
    
    let key = DataKey::Account(owner.clone());
    let mut account: Account = env.storage().persistent().get(&key).unwrap_or_else(|| panic!("Account not found"));
    
    // Once closed, cannot be reopened easily unless specified by business logic, but let's allow compliance to manage it.
    account.state = new_state;
    env.storage().persistent().set(&key, &account);
}

pub fn freeze_account(env: &Env, compliance_admin: Address, owner: Address) {
    update_account_state(env, compliance_admin, owner, AccountState::Frozen);
}

pub fn close_account(env: &Env, owner: Address) {
    owner.require_auth();
    
    let key = DataKey::Account(owner.clone());
    let mut account: Account = env.storage().persistent().get(&key).unwrap_or_else(|| panic!("Account not found"));
    
    account.state = AccountState::Closed;
    env.storage().persistent().set(&key, &account);
}
