#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, token, Address, Env,
    String,
};

const MAX_PHASE: u64 = 30 * 24 * 60 * 60;
const MAX_TITLE_LEN: u32 = 80;
const MAX_PROOF_LEN: u32 = 200;

// Ledgers close about every 5 seconds. A jar lives 90 days at most (3 phases of 30),
// so 120 days keeps every entry alive until the last refund opens.
const DAY_IN_LEDGERS: u32 = 17_280;
const TTL_EXTEND: u32 = 120 * DAY_IN_LEDGERS;
const TTL_THRESHOLD: u32 = 119 * DAY_IN_LEDGERS;

#[contracttype]
pub enum DataKey {
    Token,
    Count,
    Jar(u32),
    Pledge(u32, Address),
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Status {
    Funding = 0,
    Building = 1,
    Review = 2,
    Paid = 3,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Jar {
    pub dev: Address,
    pub title: String,
    pub goal: i128,
    pub raised: i128,
    pub approved: i128,
    pub status: Status,
    /// When the current phase ends. If it passes before payment, backers can refund.
    pub deadline: u64,
    /// Seconds the developer gets to build, and backers then get to review.
    pub work_time: u64,
    pub proof: String,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pledge {
    pub amount: i128,
    pub approved: bool,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    AmountMustBePositive = 1,
    InvalidText = 2,
    InvalidTime = 3,
    JarNotFound = 4,
    WrongPhase = 5,
    DeadlinePassed = 6,
    RefundNotAvailable = 7,
    NothingPledged = 8,
    AlreadyApproved = 9,
    DevCannotPledge = 20,
}

#[contract]
pub struct FeatureJar;

#[contractimpl]
impl FeatureJar {
    pub fn __constructor(env: Env, token: Address) {
        env.storage().instance().set(&DataKey::Token, &token);
    }

    /// A developer offers to build something for `goal`. Returns the jar id.
    pub fn create(
        env: Env,
        dev: Address,
        title: String,
        goal: i128,
        fund_time: u64,
        work_time: u64,
    ) -> u32 {
        dev.require_auth();
        if goal <= 0 {
            panic_with_error!(&env, Error::AmountMustBePositive);
        }
        check_text(&env, &title, MAX_TITLE_LEN);
        if fund_time == 0 || fund_time > MAX_PHASE || work_time == 0 || work_time > MAX_PHASE {
            panic_with_error!(&env, Error::InvalidTime);
        }

        let id = Self::count(env.clone());
        let jar = Jar {
            dev,
            title,
            goal,
            raised: 0,
            approved: 0,
            status: Status::Funding,
            deadline: env.ledger().timestamp() + fund_time,
            work_time,
            proof: String::from_str(&env, ""),
        };
        save_jar(&env, id, &jar);
        env.storage().instance().set(&DataKey::Count, &(id + 1));
        id
    }

    /// Puts money in. The contract holds it. Reaching the goal starts the build phase.
    pub fn pledge(env: Env, id: u32, from: Address, amount: i128) {
        from.require_auth();
        if amount <= 0 {
            panic_with_error!(&env, Error::AmountMustBePositive);
        }
        let mut jar = Self::jar(env.clone(), id);
        check_phase(&env, &jar, Status::Funding);
        if from == jar.dev {
            panic_with_error!(&env, Error::DevCannotPledge);
        }

        jar.raised += amount;
        if jar.raised >= jar.goal {
            jar.status = Status::Building;
            jar.deadline = env.ledger().timestamp() + jar.work_time;
        }
        save_jar(&env, id, &jar);

        let mut pledge = Self::pledge_of(env.clone(), id, from.clone());
        pledge.amount += amount;
        save_pledge(&env, id, &from, &pledge);

        token_client(&env).transfer(&from, &env.current_contract_address(), &amount);
    }

    /// The developer shares a link to the finished work, which starts the review.
    pub fn deliver(env: Env, id: u32, proof: String) {
        let mut jar = Self::jar(env.clone(), id);
        jar.dev.require_auth();
        check_phase(&env, &jar, Status::Building);
        check_text(&env, &proof, MAX_PROOF_LEN);

        jar.proof = proof;
        jar.status = Status::Review;
        jar.deadline = env.ledger().timestamp() + jar.work_time;
        save_jar(&env, id, &jar);
    }

    /// A backer accepts the work. Votes are weighted by pledge, and the developer
    /// is paid as soon as more than half of the money has approved.
    pub fn approve(env: Env, id: u32, backer: Address) {
        backer.require_auth();
        let mut jar = Self::jar(env.clone(), id);
        check_phase(&env, &jar, Status::Review);

        let mut pledge = Self::pledge_of(env.clone(), id, backer.clone());
        if pledge.amount == 0 {
            panic_with_error!(&env, Error::NothingPledged);
        }
        if pledge.approved {
            panic_with_error!(&env, Error::AlreadyApproved);
        }
        pledge.approved = true;
        save_pledge(&env, id, &backer, &pledge);

        jar.approved += pledge.amount;
        let paid = jar.approved * 2 > jar.raised;
        if paid {
            jar.status = Status::Paid;
        }
        save_jar(&env, id, &jar);

        if paid {
            token_client(&env).transfer(&env.current_contract_address(), &jar.dev, &jar.raised);
        }
    }

    /// Opens once a deadline passes without payment: goal missed, nothing delivered,
    /// or not enough approvals. Anyone can call it, but only the backer gets the money.
    pub fn refund(env: Env, id: u32, backer: Address) {
        let jar = Self::jar(env.clone(), id);
        if jar.status == Status::Paid || env.ledger().timestamp() < jar.deadline {
            panic_with_error!(&env, Error::RefundNotAvailable);
        }
        let pledge = Self::pledge_of(env.clone(), id, backer.clone());
        if pledge.amount == 0 {
            panic_with_error!(&env, Error::NothingPledged);
        }

        env.storage().persistent().remove(&DataKey::Pledge(id, backer.clone()));
        token_client(&env).transfer(&env.current_contract_address(), &backer, &pledge.amount);
    }

    pub fn jar(env: Env, id: u32) -> Jar {
        env.storage()
            .persistent()
            .get(&DataKey::Jar(id))
            .unwrap_or_else(|| panic_with_error!(&env, Error::JarNotFound))
    }

    pub fn count(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::Count).unwrap_or(0)
    }

    pub fn pledge_of(env: Env, id: u32, who: Address) -> Pledge {
        env.storage()
            .persistent()
            .get(&DataKey::Pledge(id, who))
            .unwrap_or(Pledge { amount: 0, approved: false })
    }
}

fn check_text(env: &Env, text: &String, max: u32) {
    if text.is_empty() || text.len() > max {
        panic_with_error!(env, Error::InvalidText);
    }
}

fn check_phase(env: &Env, jar: &Jar, expected: Status) {
    if jar.status != expected {
        panic_with_error!(env, Error::WrongPhase);
    }
    if env.ledger().timestamp() >= jar.deadline {
        panic_with_error!(env, Error::DeadlinePassed);
    }
}

fn token_client(env: &Env) -> token::TokenClient<'_> {
    let token: Address = env.storage().instance().get(&DataKey::Token).unwrap();
    token::TokenClient::new(env, &token)
}

fn save_jar(env: &Env, id: u32, jar: &Jar) {
    let key = DataKey::Jar(id);
    env.storage().persistent().set(&key, jar);
    env.storage().persistent().extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND);
    env.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_EXTEND);
}

fn save_pledge(env: &Env, id: u32, who: &Address, pledge: &Pledge) {
    let key = DataKey::Pledge(id, who.clone());
    env.storage().persistent().set(&key, pledge);
    env.storage().persistent().extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND);
}

mod test;
