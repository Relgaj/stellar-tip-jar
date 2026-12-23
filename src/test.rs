#![cfg(test)]
use crate::{TipJar, TipJarClient};
use soroban_sdk::{testutils::Address as _, token, Address, Env};

// Helper: creates a test token (instead of a real testnet one) and returns
// both the normal client and the "mint" (money-printing) client.
fn create_token<'a>(env: &Env, admin: &Address) -> (token::TokenClient<'a>, token::StellarAssetClient<'a>) {
    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let addr = sac.address();
    (
        token::TokenClient::new(env, &addr),
        token::StellarAssetClient::new(env, &addr),
    )
}

#[test]
fn tip_moves_money_and_records_totals() {
    let env = Env::default();
    env.mock_all_auths(); // Auto-approve all signatures in tests.

    let owner = Address::generate(&env);   // Jar owner
    let alice = Address::generate(&env);   // Tipper 1
    let bob = Address::generate(&env);     // Tipper 2
    let token_admin = Address::generate(&env);

    let (token, token_mint) = create_token(&env, &token_admin);

    // Give Alice and Bob some starting balance.
    token_mint.mint(&alice, &1000);
    token_mint.mint(&bob, &1000);

    // Deploy the tip jar with its owner and token.
    let contract = env.register(TipJar, (owner.clone(), token.address.clone()));
    let jar = TipJarClient::new(&env, &contract);

    // Total should start at 0.
    assert_eq!(jar.total(), 0);

    // Alice tips 100, Bob tips 250.
    jar.tip(&alice, &100);
    jar.tip(&bob, &250);

    // Is the total correct?
    assert_eq!(jar.total(), 350);

    // Is the per-person amount correct?
    assert_eq!(jar.tips_by(&alice), 100);
    assert_eq!(jar.tips_by(&bob), 250);

    // Did the money actually move? The owner's balance should be 350.
    assert_eq!(token.balance(&owner), 350);
    // Alice's balance should be 1000 - 100 = 900.
    assert_eq!(token.balance(&alice), 900);

    // Tipping again should increase the totals.
    jar.tip(&alice, &50);
    assert_eq!(jar.tips_by(&alice), 150);
    assert_eq!(jar.total(), 400);

    // Is the owner correct?
    assert_eq!(jar.owner(), owner);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn tip_rejects_zero_or_negative() {
    let env = Env::default();
    env.mock_all_auths();

    let owner = Address::generate(&env);
    let alice = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let (token, token_mint) = create_token(&env, &token_admin);
    token_mint.mint(&alice, &1000);

    let contract = env.register(TipJar, (owner.clone(), token.address.clone()));
    let jar = TipJarClient::new(&env, &contract);

    // A tip of 0 is invalid -> the contract must stop with an error.
    jar.tip(&alice, &0);
}
