#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, token, Address, Env,
};

// Bu kontratın blockchain üzerinde sakladığı veriler için anahtarlar.
// (Bir dolabın gözlerini isimlendirmek gibi düşün.)
#[contracttype]
pub enum DataKey {
    Owner,         // Bahşişleri alacak kişi (kavanozun sahibi)
    Token,         // Hangi token ile bahşiş veriliyor (ör. XLM)
    Total,         // Şimdiye kadar toplanan toplam miktar
    Tips(Address), // Belirli bir kişinin verdiği toplam bahşiş
}

// Hata türleri. Bir şey ters giderse kontrat bunlardan biriyle durur.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    AmountMustBePositive = 1, // Miktar sıfır veya eksi olamaz
}

#[contract]
pub struct TipJar;

#[contractimpl]
impl TipJar {
    // Kontrat deploy edilirken BİR KEZ, otomatik çalışır.
    // Kavanozu kurar: sahibi kim, hangi token kullanılacak.
    pub fn __constructor(env: Env, owner: Address, token: Address) {
        env.storage().instance().set(&DataKey::Owner, &owner);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::Total, &0i128);
    }

    // Birisi bahşiş bırakır.
    // `from`: parayı gönderen kişi. `amount`: ne kadar.
    pub fn tip(env: Env, from: Address, amount: i128) {
        // Gönderen kişi bu işleme izin vermeli (imzalamalı).
        // Yani başkası senin adına para gönderemez.
        from.require_auth();

        // Miktar pozitif değilse işlemi reddet.
        if amount <= 0 {
            panic_with_error!(&env, Error::AmountMustBePositive);
        }

        let token: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let owner: Address = env.storage().instance().get(&DataKey::Owner).unwrap();

        // Gerçek para hareketi: token'ı gönderenden kavanoz sahibine aktar.
        let client = token::TokenClient::new(&env, &token);
        client.transfer(&from, &owner, &amount);

        // Toplam sayacı güncelle.
        let total: i128 = env.storage().instance().get(&DataKey::Total).unwrap_or(0);
        env.storage().instance().set(&DataKey::Total, &(total + amount));

        // Bu kişinin verdiği toplamı güncelle.
        let key = DataKey::Tips(from.clone());
        let prev: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        env.storage().persistent().set(&key, &(prev + amount));
    }

    // Toplam toplanan bahşiş. Herkes görebilir, kimse değiştiremez.
    pub fn total(env: Env) -> i128 {
        env.storage().instance().get(&DataKey::Total).unwrap_or(0)
    }

    // Belirli bir kişinin verdiği toplam bahşiş.
    pub fn tips_by(env: Env, who: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Tips(who))
            .unwrap_or(0)
    }

    // Kavanozun sahibi kim?
    pub fn owner(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Owner).unwrap()
    }
}

mod test;
