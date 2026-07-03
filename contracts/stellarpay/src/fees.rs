use soroban_sdk::{contracttype, Address, Env};
use crate::ledger::{record_transfer, TxReference};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FeeSchedule {
    Flat(i128),
    BasisPoints(u32),
}

#[contracttype]
pub enum DataKey {
    AssetFee(Address),
    TreasuryAccount,
}

pub fn get_fee(env: &Env, asset: Address, amount: i128) -> i128 {
    let schedule: Option<FeeSchedule> = env.storage().persistent().get(&DataKey::AssetFee(asset));
    match schedule {
        Some(FeeSchedule::Flat(f)) => f,
        Some(FeeSchedule::BasisPoints(bps)) => {
            (amount.checked_mul(bps as i128).unwrap()) / 10000
        }
        None => 0,
    }
}

pub fn collect_fee(env: &Env, from: Address, asset: Address, amount: i128) -> i128 {
    let fee = get_fee(env, asset.clone(), amount);
    if fee > 0 {
        let treasury: Address = env.storage().instance().get(&DataKey::TreasuryAccount).unwrap_or_else(|| panic!("Treasury not set"));
        // Transfer fee to treasury
        record_transfer(env, from, treasury, asset, fee);
    }
    fee
}
