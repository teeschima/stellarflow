use soroban_sdk::{contracttype, Address, BytesN, Env, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EntryDirection {
    Debit,
    Credit,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TxReference {
    Transfer(u64),
    Hold(u64),
    Reversal(u64),
    FeeCollection(u64),
    Deposit(u64),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LedgerEntry {
    pub entry_id: u64,
    pub account: Address,
    pub asset: Address,
    pub direction: EntryDirection,
    pub amount: i128,
    pub balance_after: i128,
    pub reference: TxReference,
    pub timestamp: u64,
}

#[contracttype]
pub enum DataKey {
    NextEntryId,
    NextTxId,
    LedgerEntry(u64),
    AccountEntries(Address),
    Balance(Address, Address), // (account, asset)
    Idempotency(Address, BytesN<32>),
}

fn get_next_entry_id(env: &Env) -> u64 {
    let id: u64 = env.storage().instance().get(&DataKey::NextEntryId).unwrap_or(0);
    env.storage().instance().set(&DataKey::NextEntryId, &(id + 1));
    id
}

pub fn get_next_tx_id(env: &Env) -> u64 {
    let id: u64 = env.storage().instance().get(&DataKey::NextTxId).unwrap_or(0);
    env.storage().instance().set(&DataKey::NextTxId, &(id + 1));
    id
}

pub fn check_and_set_idempotency(env: &Env, caller: Address, key: BytesN<32>) {
    let db_key = DataKey::Idempotency(caller.clone(), key.clone());
    if env.storage().persistent().has(&db_key) {
        panic!("Duplicate transaction (idempotency key already used)");
    }
    env.storage().persistent().set(&db_key, &true);
}

pub fn get_balance(env: &Env, account: Address, asset: Address) -> i128 {
    env.storage().persistent().get(&DataKey::Balance(account, asset)).unwrap_or(0)
}

fn set_balance(env: &Env, account: Address, asset: Address, balance: i128) {
    env.storage().persistent().set(&DataKey::Balance(account, asset), &balance);
}

fn append_account_entry(env: &Env, account: Address, entry_id: u64) {
    let key = DataKey::AccountEntries(account);
    let mut entries: Vec<u64> = env.storage().persistent().get(&key).unwrap_or_else(|| Vec::new(env));
    entries.push_back(entry_id);
    env.storage().persistent().set(&key, &entries);
}

pub fn record_transfer(
    env: &Env,
    from: Address,
    to: Address,
    asset: Address,
    amount: i128,
) -> u64 {
    if amount <= 0 {
        panic!("Amount must be positive");
    }
    
    let tx_id = get_next_tx_id(env);
    let reference = TxReference::Transfer(tx_id);
    
    // Debit
    let from_balance = get_balance(env, from.clone(), asset.clone());
    let new_from_balance = from_balance.checked_sub(amount).unwrap_or_else(|| panic!("Insufficient balance"));
    set_balance(env, from.clone(), asset.clone(), new_from_balance);
    
    let debit_entry_id = get_next_entry_id(env);
    let debit_entry = LedgerEntry {
        entry_id: debit_entry_id,
        account: from.clone(),
        asset: asset.clone(),
        direction: EntryDirection::Debit,
        amount,
        balance_after: new_from_balance,
        reference: reference.clone(),
        timestamp: env.ledger().timestamp(),
    };
    env.storage().persistent().set(&DataKey::LedgerEntry(debit_entry_id), &debit_entry);
    append_account_entry(env, from, debit_entry_id);
    
    // Credit
    let to_balance = get_balance(env, to.clone(), asset.clone());
    let new_to_balance = to_balance.checked_add(amount).unwrap_or_else(|| panic!("Balance overflow"));
    set_balance(env, to.clone(), asset.clone(), new_to_balance);
    
    let credit_entry_id = get_next_entry_id(env);
    let credit_entry = LedgerEntry {
        entry_id: credit_entry_id,
        account: to.clone(),
        asset: asset.clone(),
        direction: EntryDirection::Credit,
        amount,
        balance_after: new_to_balance,
        reference,
        timestamp: env.ledger().timestamp(),
    };
    env.storage().persistent().set(&DataKey::LedgerEntry(credit_entry_id), &credit_entry);
    append_account_entry(env, to, credit_entry_id);
    
    tx_id
}

pub fn record_system_deposit(env: &Env, to: Address, asset: Address, amount: i128) -> u64 {
    if amount <= 0 {
        panic!("Amount must be positive");
    }
    
    let tx_id = get_next_tx_id(env);
    let reference = TxReference::Deposit(tx_id);
    
    // Credit
    let to_balance = get_balance(env, to.clone(), asset.clone());
    let new_to_balance = to_balance.checked_add(amount).unwrap_or_else(|| panic!("Balance overflow"));
    set_balance(env, to.clone(), asset.clone(), new_to_balance);
    
    let credit_entry_id = get_next_entry_id(env);
    let credit_entry = LedgerEntry {
        entry_id: credit_entry_id,
        account: to.clone(),
        asset: asset.clone(),
        direction: EntryDirection::Credit,
        amount,
        balance_after: new_to_balance,
        reference,
        timestamp: env.ledger().timestamp(),
    };
    env.storage().persistent().set(&DataKey::LedgerEntry(credit_entry_id), &credit_entry);
    append_account_entry(env, to, credit_entry_id);
    
    tx_id
}

pub fn get_ledger_entries(env: &Env, account: Address, start_idx: u32, limit: u32) -> Vec<LedgerEntry> {
    let key = DataKey::AccountEntries(account);
    let entries_ids: Vec<u64> = env.storage().persistent().get(&key).unwrap_or_else(|| Vec::new(env));
    
    let mut result = Vec::new(env);
    let total = entries_ids.len();
    
    let end_idx = start_idx.saturating_add(limit);
    let end_idx = if end_idx > total { total } else { end_idx };
    
    for i in start_idx..end_idx {
        let entry_id = entries_ids.get(i).unwrap();
        let entry: LedgerEntry = env.storage().persistent().get(&DataKey::LedgerEntry(entry_id)).unwrap();
        result.push_back(entry);
    }
    
    result
}

pub fn reconcile(env: &Env, account: Address, asset: Address) -> bool {
    let key = DataKey::AccountEntries(account.clone());
    let entries_ids: Vec<u64> = env.storage().persistent().get(&key).unwrap_or_else(|| Vec::new(env));
    
    let mut computed_balance: i128 = 0;
    
    for entry_id in entries_ids.iter() {
        let entry: LedgerEntry = env.storage().persistent().get(&DataKey::LedgerEntry(entry_id)).unwrap();
        if entry.asset == asset {
            match entry.direction {
                EntryDirection::Credit => {
                    computed_balance = computed_balance.checked_add(entry.amount).unwrap();
                }
                EntryDirection::Debit => {
                    computed_balance = computed_balance.checked_sub(entry.amount).unwrap();
                }
            }
        }
    }
    
    let cached_balance = get_balance(env, account, asset);
    computed_balance == cached_balance
}
