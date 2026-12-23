#![cfg(test)]
use crate::{Error, FeatureJar, FeatureJarClient, Status};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token, Address, Env, String,
};

const HOUR: u64 = 3600;

struct Setup<'a> {
    env: Env,
    jars: FeatureJarClient<'a>,
    token: token::TokenClient<'a>,
    dev: Address,
    alice: Address,
    bob: Address,
}

fn setup<'a>() -> Setup<'a> {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(1_000_000);

    let sac = env.register_stellar_asset_contract_v2(Address::generate(&env));
    let mint = token::StellarAssetClient::new(&env, &sac.address());
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    mint.mint(&alice, &1000);
    mint.mint(&bob, &1000);

    let id = env.register(FeatureJar, (sac.address(),));
    Setup {
        jars: FeatureJarClient::new(&env, &id),
        token: token::TokenClient::new(&env, &sac.address()),
        dev: Address::generate(&env),
        env,
        alice,
        bob,
    }
}

impl Setup<'_> {
    fn text(&self, s: &str) -> String {
        String::from_str(&self.env, s)
    }

    fn open(&self, goal: i128) -> u32 {
        self.jars.create(&self.dev, &self.text("Add dark mode"), &goal, &HOUR, &HOUR)
    }

    fn deliver(&self, id: u32) {
        self.jars.deliver(&id, &self.text("https://github.com/x/y/pull/1"));
    }

    fn wait(&self, secs: u64) {
        let now = self.env.ledger().timestamp();
        self.env.ledger().set_timestamp(now + secs);
    }

    fn balances(&self) -> (i128, i128, i128, i128) {
        let b = |a: &Address| self.token.balance(a);
        (b(&self.dev), b(&self.alice), b(&self.bob), b(&self.jars.address))
    }
}

#[test]
fn dev_is_paid_once_most_of_the_money_approves() {
    let s = setup();
    let id = s.open(300);
    s.jars.pledge(&id, &s.alice, &100);
    assert_eq!(s.jars.jar(&id).status, Status::Funding);
    s.jars.pledge(&id, &s.bob, &200);
    assert_eq!(s.jars.jar(&id).status, Status::Building);

    s.deliver(id);
    s.jars.approve(&id, &s.alice);
    assert_eq!(s.balances(), (0, 900, 800, 300));

    s.jars.approve(&id, &s.bob);
    assert_eq!(s.jars.jar(&id).status, Status::Paid);
    assert_eq!(s.balances(), (300, 900, 800, 0));

    s.wait(HOUR);
    assert_eq!(s.jars.try_refund(&id, &s.alice), Err(Ok(Error::RefundNotAvailable.into())));
}

#[test]
fn exactly_half_is_not_enough() {
    let s = setup();
    let id = s.open(200);
    s.jars.pledge(&id, &s.alice, &100);
    s.jars.pledge(&id, &s.bob, &100);
    s.deliver(id);
    s.jars.approve(&id, &s.alice);
    assert_eq!(s.jars.jar(&id).status, Status::Review);
    assert_eq!(s.jars.try_approve(&id, &s.alice), Err(Ok(Error::AlreadyApproved.into())));

    s.wait(HOUR);
    assert_eq!(s.jars.try_approve(&id, &s.bob), Err(Ok(Error::DeadlinePassed.into())));
    s.jars.refund(&id, &s.alice);
    s.jars.refund(&id, &s.bob);
    assert_eq!(s.balances(), (0, 1000, 1000, 0));
}

#[test]
fn refund_when_goal_is_missed() {
    let s = setup();
    let id = s.open(500);
    s.jars.pledge(&id, &s.alice, &100);
    s.jars.pledge(&id, &s.alice, &50);
    assert_eq!(s.jars.try_refund(&id, &s.alice), Err(Ok(Error::RefundNotAvailable.into())));

    s.wait(HOUR);
    assert_eq!(s.jars.try_pledge(&id, &s.bob, &400), Err(Ok(Error::DeadlinePassed.into())));
    s.jars.refund(&id, &s.alice);
    assert_eq!(s.balances(), (0, 1000, 1000, 0));
    assert_eq!(s.jars.try_refund(&id, &s.alice), Err(Ok(Error::NothingPledged.into())));
}

#[test]
fn refund_when_nothing_is_delivered() {
    let s = setup();
    let id = s.open(100);
    s.jars.pledge(&id, &s.alice, &100);
    s.wait(HOUR);
    let late = s.text("https://late.example");
    assert_eq!(s.jars.try_deliver(&id, &late), Err(Ok(Error::DeadlinePassed.into())));
    s.jars.refund(&id, &s.alice);
    assert_eq!(s.balances(), (0, 1000, 1000, 0));
}

#[test]
fn steps_only_work_in_their_own_phase() {
    let s = setup();
    let id = s.open(100);
    let link = s.text("https://x.example");
    let wrong = Err(Ok(Error::WrongPhase.into()));
    assert_eq!(s.jars.try_deliver(&id, &link), wrong);
    assert_eq!(s.jars.try_pledge(&id, &s.dev, &10), Err(Ok(Error::DevCannotPledge.into())));

    s.jars.pledge(&id, &s.alice, &100);
    assert_eq!(s.jars.try_pledge(&id, &s.bob, &10), Err(Ok(Error::WrongPhase.into())));
    assert_eq!(s.jars.try_approve(&id, &s.alice), Err(Ok(Error::WrongPhase.into())));

    s.deliver(id);
    assert_eq!(s.jars.try_approve(&id, &s.bob), Err(Ok(Error::NothingPledged.into())));
}

#[test]
fn jars_keep_their_money_apart() {
    let s = setup();
    let (paid, missed) = (s.open(100), s.open(900));
    s.jars.pledge(&paid, &s.alice, &100);
    s.jars.pledge(&missed, &s.alice, &400);
    s.deliver(paid);
    s.jars.approve(&paid, &s.alice);
    assert_eq!(s.balances(), (100, 500, 1000, 400));

    s.wait(HOUR);
    s.jars.refund(&missed, &s.alice);
    assert_eq!(s.balances(), (100, 900, 1000, 0));
    assert_eq!(s.jars.count(), 2);
}

#[test]
fn rejects_bad_input() {
    let s = setup();
    let ok = s.text("ok");
    let create = |t: &String, goal: i128, fund: u64, work: u64| {
        s.jars.try_create(&s.dev, t, &goal, &fund, &work).unwrap_err().unwrap()
    };
    assert_eq!(create(&ok, 0, HOUR, HOUR), Error::AmountMustBePositive.into());
    assert_eq!(create(&s.text(""), 10, HOUR, HOUR), Error::InvalidText.into());
    assert_eq!(create(&ok, 10, 0, HOUR), Error::InvalidTime.into());
    assert_eq!(create(&ok, 10, HOUR, 31 * 24 * HOUR), Error::InvalidTime.into());

    let id = s.open(100);
    assert_eq!(s.jars.try_pledge(&id, &s.alice, &-5), Err(Ok(Error::AmountMustBePositive.into())));
    assert!(s.jars.try_pledge(&99, &s.alice, &5).is_err());
}

#[test]
fn signatures_are_required() {
    let s = setup();
    let id = s.open(100);
    s.jars.pledge(&id, &s.alice, &100);
    s.env.set_auths(&[]);
    assert!(s.jars.try_deliver(&id, &s.text("https://x.example")).is_err());
    assert!(s.jars.try_create(&s.dev, &s.text("x"), &10, &HOUR, &HOUR).is_err());

    s.env.mock_all_auths();
    s.deliver(id);
    s.env.set_auths(&[]);
    assert!(s.jars.try_approve(&id, &s.alice).is_err());
    assert_eq!(s.token.balance(&s.dev), 0);
}
