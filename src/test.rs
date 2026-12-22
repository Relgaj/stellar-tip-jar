#![cfg(test)]
use crate::{TipJar, TipJarClient};
use soroban_sdk::{testutils::Address as _, token, Address, Env};

// Yardımcı: testnet yerine test ortamında bir token oluşturur ve
// hem normal istemciyi hem de "mint" (para basma) istemcisini döndürür.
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
    env.mock_all_auths(); // Testte tüm imzaları otomatik onayla.

    let owner = Address::generate(&env);   // Kavanoz sahibi
    let alice = Address::generate(&env);   // Bahşiş veren 1
    let bob = Address::generate(&env);     // Bahşiş veren 2
    let token_admin = Address::generate(&env);

    let (token, token_mint) = create_token(&env, &token_admin);

    // Alice ve Bob'a başlangıç parası verelim.
    token_mint.mint(&alice, &1000);
    token_mint.mint(&bob, &1000);

    // Tip jar kontratını, sahibi ve token'ı ile deploy et.
    let contract = env.register(TipJar, (owner.clone(), token.address.clone()));
    let jar = TipJarClient::new(&env, &contract);

    // Başlangıçta toplam 0 olmalı.
    assert_eq!(jar.total(), 0);

    // Alice 100, Bob 250 bahşiş bıraksın.
    jar.tip(&alice, &100);
    jar.tip(&bob, &250);

    // Toplam doğru mu?
    assert_eq!(jar.total(), 350);

    // Kişi bazında doğru mu?
    assert_eq!(jar.tips_by(&alice), 100);
    assert_eq!(jar.tips_by(&bob), 250);

    // Gerçekten para taşındı mı? Sahibin bakiyesi 350 olmalı.
    assert_eq!(token.balance(&owner), 350);
    // Alice'in bakiyesi 1000 - 100 = 900.
    assert_eq!(token.balance(&alice), 900);

    // Aynı kişi tekrar bahşiş verince toplamı artmalı.
    jar.tip(&alice, &50);
    assert_eq!(jar.tips_by(&alice), 150);
    assert_eq!(jar.total(), 400);

    // Sahip bilgisi doğru mu?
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

    // 0 bahşiş geçersiz olmalı -> kontrat hata ile durmalı.
    jar.tip(&alice, &0);
}
