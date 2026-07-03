use core::cmp::min;
use crate::types::Stream;

pub fn withdrawable_amount(stream: &Stream, current_time: u64) -> i128 {
    let effective_time = min(current_time, stream.end_time);
    if effective_time <= stream.start_time {
        return 0;
    }
    let elapsed = effective_time.saturating_sub(stream.start_time);
    let accrued = (elapsed as i128).saturating_mul(stream.rate_per_second);
    accrued.saturating_sub(stream.withdrawn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{Address, Env};
    use crate::types::StreamState;

    #[test]
    fn test_withdrawable_amount() {
        let env = Env::default();
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        let asset = Address::generate(&env);
        
        let stream = Stream {
            stream_id: 1,
            sender,
            recipient,
            asset,
            deposited: 1000,
            withdrawn: 0,
            rate_per_second: 10,
            start_time: 100,
            end_time: 200,
            cancelable: true,
            pausable: false,
            state: StreamState::Active,
        };
        
        // Before start
        assert_eq!(withdrawable_amount(&stream, 50), 0);
        // At start
        assert_eq!(withdrawable_amount(&stream, 100), 0);
        // Halfway
        assert_eq!(withdrawable_amount(&stream, 150), 500);
        // At end
        assert_eq!(withdrawable_amount(&stream, 200), 1000);
        // After end (should cap at deposited)
        assert_eq!(withdrawable_amount(&stream, 250), 1000);
    }
}
