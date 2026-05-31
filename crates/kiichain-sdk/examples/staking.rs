use kiichain_sdk::{staking::Staking, types::Coin};

fn main() {
    let msg = Staking::delegate_msg(
        "kii1delegator",
        "kiivaloper1validator",
        Coin::new("ukii", 1_000_000),
    );
    println!("{}", serde_json::to_string_pretty(&msg).unwrap());
}

