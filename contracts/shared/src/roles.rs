use soroban_sdk::{contracttype, Address, Env};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Role {
    Admin,
    Compliance,
    Pauser,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RoleDataKey {
    Admin(Role),
    Member(Role, Address),
}

pub fn has_role(env: &Env, role: Role, account: Address) -> bool {
    let key = RoleDataKey::Member(role, account);
    env.storage().instance().has(&key)
}

pub fn require_role(env: &Env, role: Role, account: Address) {
    account.require_auth();
    if !has_role(env, role.clone(), account.clone()) {
        panic!("Unauthorized: missing role");
    }
}

pub fn grant_role(env: &Env, role: Role, account: Address) {
    let key = RoleDataKey::Member(role, account);
    env.storage().instance().set(&key, &true);
}

pub fn revoke_role(env: &Env, role: Role, account: Address) {
    let key = RoleDataKey::Member(role, account);
    env.storage().instance().remove(&key);
}
