#![no_std]
//! SpareKey: a vault with a daily key and a post-quantum (ML-DSA-65) spare.
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, panic_with_error, token, xdr::ToXdr, Address, Bytes, BytesN, Env};

#[contracttype]
#[derive(Clone)]
pub struct Vault {
    pub owner: Address,
    pub token: Address,
    pub limit: i128,
    pub delay: u64,
    pub window_start: u64,
    pub spent: i128,
    pub pending: Option<(Address, i128, u64)>,
    pub frozen: bool,
    pub nonce: u64,
}
#[contracterror]
#[derive(Clone, Copy)]
pub enum Error { Frozen = 1, BadAmount = 2, NothingPending = 3, TooEarly = 4 }

#[contract]
pub struct SpareKey;

fn load(e: &Env) -> Vault { e.storage().instance().get(&0u32).unwrap() }
fn save(e: &Env, v: &Vault) {
    e.storage().instance().set(&0u32, v);
    e.storage().instance().extend_ttl(100_000, 500_000);
}
fn owner_vault(e: &Env) -> Vault {
    let v = load(e);
    v.owner.require_auth();
    if v.frozen { panic_with_error!(e, Error::Frozen); }
    v
}
fn pay(e: &Env, v: &Vault, to: &Address, amount: i128) {
    token::Client::new(e, &v.token).transfer(&e.current_contract_address(), to, &amount);
}
fn message(e: &Env, action: u32, who: &Address, nonce: u64) -> Bytes {
    let mut m = Bytes::from_array(e, &action.to_be_bytes());
    m.extend_from_array(&nonce.to_be_bytes());
    m.append(&e.current_contract_address().to_xdr(e));
    m.append(&who.clone().to_xdr(e));
    m
}
fn check_spare(e: &Env, v: &mut Vault, action: u32, who: &Address, sig: &BytesN<3309>) {
    let key: BytesN<1952> = e.storage().instance().get(&1u32).unwrap();
    let context = Bytes::from_slice(e, b"sparekey");
    e.crypto().ml_dsa_65_verify(&key, &message(e, action, who, v.nonce), sig, &context);
    v.nonce += 1;
}

#[contractimpl]
impl SpareKey {
    pub fn __constructor(e: Env, owner: Address, spare: BytesN<1952>, token: Address, limit: i128, delay: u64) {
        e.storage().instance().set(&1u32, &spare);
        save(&e, &Vault { owner, token, limit, delay, window_start: 0, spent: 0, pending: None, frozen: false, nonce: 0 });
    }
    pub fn state(e: Env) -> Vault { load(&e) }
    /// Bytes the spare key signs. action: 1 freeze, 2 recover.
    pub fn challenge(e: Env, action: u32, who: Address) -> Bytes {
        message(&e, action, &who, load(&e).nonce)
    }
    /// Sends now if within the window limit, otherwise queues it.
    pub fn withdraw(e: Env, to: Address, amount: i128) {
        let mut v = owner_vault(&e);
        if amount <= 0 { panic_with_error!(&e, Error::BadAmount); }
        let now = e.ledger().timestamp();
        if now >= v.window_start + v.delay {
            v.window_start = now;
            v.spent = 0;
        }
        if amount <= v.limit - v.spent {
            v.spent += amount;
            pay(&e, &v, &to, amount);
        } else {
            v.pending = Some((to, amount, now + v.delay));
        }
        save(&e, &v);
    }
    pub fn execute(e: Env) {
        let mut v = owner_vault(&e);
        let Some((to, amount, unlock)) = v.pending.clone() else {
            panic_with_error!(&e, Error::NothingPending)
        };
        if e.ledger().timestamp() < unlock { panic_with_error!(&e, Error::TooEarly); }
        v.pending = None;
        pay(&e, &v, &to, amount);
        save(&e, &v);
    }
    /// Anyone can submit this; only the spare key can sign it.
    pub fn freeze(e: Env, signature: BytesN<3309>) {
        let mut v = load(&e);
        let me = e.current_contract_address();
        check_spare(&e, &mut v, 1, &me, &signature);
        v.frozen = true;
        v.pending = None;
        save(&e, &v);
    }
    pub fn recover(e: Env, new_owner: Address, signature: BytesN<3309>) {
        let mut v = load(&e);
        check_spare(&e, &mut v, 2, &new_owner, &signature);
        v.owner = new_owner;
        v.frozen = false;
        v.pending = None;
        save(&e, &v);
    }
}
