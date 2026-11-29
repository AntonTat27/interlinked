#![no_std]
extern crate alloc;

mod admin;
mod api_key;
mod base64_url;
mod contract;
mod custom_account;
mod error;
mod groth16_bls12_381;
mod passkey;
mod shortener;
mod storage;
#[cfg(test)]
mod test;
mod upgrade;
mod zk_verifier;
