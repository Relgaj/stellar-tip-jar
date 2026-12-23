#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, token, Address, Env,
};

// Keys for the data this contract stores on-chain.
// (Think of them as labeled drawers in a cabinet.)
#[contracttype]
pub enum DataKey {
    Owner,         // Who receives the tips (the jar's owner)
    Token,         // Which token tips are paid in (e.g. XLM)
    Total,         // Total amount collected so far
    Tips(Address), // How much a specific person has tipped
}

// Error types. If something goes wrong, the contract stops with one of these.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    AmountMustBePositive = 1, // Amount cannot be zero or negative
}

#[contract]
pub struct TipJar;

#[contractimpl]
impl TipJar {
    // Runs ONCE, automatically, when the contract is deployed.
    // Sets up the jar: who owns it and which token it accepts.
    pub fn __constructor(env: Env, owner: Address, token: Address) {
        env.storage().instance().set(&DataKey::Owner, &owner);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::Total, &0i128);
    }

    // Someone leaves a tip.
    // `from`: the person sending the money. `amount`: how much.
    pub fn tip(env: Env, from: Address, amount: i128) {
        // The sender must authorize this call (sign it).
        // So nobody can send money on someone else's behalf.
        from.require_auth();

        // Reject the call if the amount is not positive.
        if amount <= 0 {
            panic_with_error!(&env, Error::AmountMustBePositive);
        }

        let token: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let owner: Address = env.storage().instance().get(&DataKey::Owner).unwrap();

        // The real money movement: transfer the token from the sender to the owner.
        let client = token::TokenClient::new(&env, &token);
        client.transfer(&from, &owner, &amount);

        // Update the running total.
        let total: i128 = env.storage().instance().get(&DataKey::Total).unwrap_or(0);
        env.storage().instance().set(&DataKey::Total, &(total + amount));

        // Update this person's lifetime total.
        let key = DataKey::Tips(from.clone());
        let prev: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        env.storage().persistent().set(&key, &(prev + amount));
    }

    // Total tips collected. Anyone can read it, nobody can fake it.
    pub fn total(env: Env) -> i128 {
        env.storage().instance().get(&DataKey::Total).unwrap_or(0)
    }

    // How much a specific person has tipped.
    pub fn tips_by(env: Env, who: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Tips(who))
            .unwrap_or(0)
    }

    // Who owns the jar?
    pub fn owner(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Owner).unwrap()
    }
}

mod test;
