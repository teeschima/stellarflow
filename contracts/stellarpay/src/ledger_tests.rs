#[cfg(test)]
mod test {
    use super::*;
    use proptest::prelude::*;
    use soroban_sdk::{testutils::Address as _, Address, Env};

    // A simple proptest for ledger logic to verify sum of debits == sum of credits
    proptest! {
        #[test]
        fn test_ledger_preserves_balance_sum(amount in 1..1000000i128) {
            let env = Env::default();
            env.mock_all_auths();
            
            let from = Address::generate(&env);
            let to = Address::generate(&env);
            let asset = Address::generate(&env);
            
            // Seed the account
            record_system_deposit(&env, from.clone(), asset.clone(), amount);
            
            // Initial total balance in system
            let initial_total = get_balance(&env, from.clone(), asset.clone()) + get_balance(&env, to.clone(), asset.clone());
            
            // Transfer
            record_transfer(&env, from.clone(), to.clone(), asset.clone(), amount / 2);
            
            // Check invariant
            let final_total = get_balance(&env, from.clone(), asset.clone()) + get_balance(&env, to.clone(), asset.clone());
            
            assert_eq!(initial_total, final_total);
            assert!(reconcile(&env, from.clone(), asset.clone()));
            assert!(reconcile(&env, to.clone(), asset.clone()));
        }
    }
}
