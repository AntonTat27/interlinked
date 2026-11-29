//! The account's passkeys and recovery codes. Nothing here checks the caller:
//! every function that changes data is wrapped with `require_admin` in `contract.rs`.

use crate::error::Error;
use crate::storage::{Passkey, PASSKEYS, PUBLIC_KEY, RECOVERY_CODES, WEB_AUT_CREDENTIALS};
use soroban_sdk::{BytesN, Env, String, Vec};

/// The most passkeys an account can hold.
pub(crate) const MAX_PASSKEYS: u32 = 5;
/// The most unused recovery codes an account can hold.
pub(crate) const MAX_RECOVERY_CODES: u32 = 10;

pub struct Passkeys;

impl Passkeys {
    /// All passkeys of the account. An account saved before there was a list has
    /// one passkey under the two old keys.
    ///
    /// An archived entry cannot be mistaken for a missing one: the ledger refuses
    /// to run a call that reads it until it is restored.
    pub fn list(env: &Env) -> Vec<Passkey> {
        let store = env.storage().persistent();
        if let Some(list) = store.get(&PASSKEYS) {
            return list;
        }
        let mut list = Vec::new(env);
        if let (Some(public_key), Some(credential)) =
            (store.get(&PUBLIC_KEY), store.get(&WEB_AUT_CREDENTIALS))
        {
            list.push_back(Passkey {
                public_key,
                credential,
            });
        }
        list
    }

    /// Saves the first passkey. It works once in the life of the account.
    pub fn set_first(env: &Env, public_key: BytesN<65>, credential: String) -> Result<(), Error> {
        let store = env.storage().persistent();
        // either old key alone also means that a passkey was saved before
        if store.has(&PASSKEYS) || store.has(&PUBLIC_KEY) || store.has(&WEB_AUT_CREDENTIALS) {
            return Err(Error::AlreadyInitiated);
        }
        let mut list = Vec::new(env);
        list.push_back(Passkey {
            public_key,
            credential,
        });
        Self::save(env, &list);
        Ok(())
    }

    pub fn add(env: &Env, public_key: BytesN<65>, credential: String) -> Result<(), Error> {
        let mut list = Self::list(env);
        if list.is_empty() {
            return Err(Error::NotInitiated);
        }
        Self::append(&mut list, public_key, credential)?;
        Self::save(env, &list);
        Ok(())
    }

    /// Removes a passkey. The last one cannot be removed.
    pub fn remove(env: &Env, public_key: BytesN<65>) -> Result<(), Error> {
        let mut list = Self::list(env);
        let index = Self::position(&list, &public_key).ok_or(Error::PasskeyNotFound)?;
        if list.len() == 1 {
            return Err(Error::LastPasskey);
        }
        list.remove(index);
        Self::save(env, &list);
        Ok(())
    }

    /// Replaces all recovery codes with new ones, given as hashes.
    pub fn set_recovery_codes(env: &Env, hashes: Vec<BytesN<32>>) -> Result<(), Error> {
        if Self::list(env).is_empty() {
            return Err(Error::NotInitiated);
        }
        if hashes.len() > MAX_RECOVERY_CODES {
            return Err(Error::TooManyRecoveryCodes);
        }
        env.storage().persistent().set(&RECOVERY_CODES, &hashes);
        Ok(())
    }

    pub fn recovery_codes_left(env: &Env) -> u32 {
        Self::codes(env).len()
    }

    /// Uses up a recovery code and saves a new passkey in the same call.
    /// `replace` names a lost passkey to drop, which is needed when the list is full.
    pub fn recover(
        env: &Env,
        code_hash: BytesN<32>,
        public_key: BytesN<65>,
        credential: String,
        replace: Option<BytesN<65>>,
    ) -> Result<(), Error> {
        let mut codes = Self::codes(env);
        let code = codes
            .first_index_of(&code_hash)
            .ok_or(Error::UnknownRecoveryCode)?;

        let mut list = Self::list(env);
        if list.is_empty() {
            return Err(Error::NotInitiated);
        }
        if let Some(lost) = replace {
            let index = Self::position(&list, &lost).ok_or(Error::PasskeyNotFound)?;
            list.remove(index);
        }
        Self::append(&mut list, public_key, credential)?;

        // the same code may have been given twice
        codes.remove(code);
        while let Some(copy) = codes.first_index_of(&code_hash) {
            codes.remove(copy);
        }
        env.storage().persistent().set(&RECOVERY_CODES, &codes);
        Self::save(env, &list);
        Ok(())
    }

    fn codes(env: &Env) -> Vec<BytesN<32>> {
        env.storage()
            .persistent()
            .get(&RECOVERY_CODES)
            .unwrap_or(Vec::new(env))
    }

    pub fn position(list: &Vec<Passkey>, public_key: &BytesN<65>) -> Option<u32> {
        for (index, passkey) in list.iter().enumerate() {
            if passkey.public_key == *public_key {
                return Some(index as u32);
            }
        }
        None
    }

    fn append(
        list: &mut Vec<Passkey>,
        public_key: BytesN<65>,
        credential: String,
    ) -> Result<(), Error> {
        if Self::position(list, &public_key).is_some() {
            return Err(Error::PasskeyExists);
        }
        if list.len() >= MAX_PASSKEYS {
            return Err(Error::TooManyPasskeys);
        }
        list.push_back(Passkey {
            public_key,
            credential,
        });
        Ok(())
    }

    /// Writes the list and drops the old single-passkey keys, which the list replaces.
    fn save(env: &Env, list: &Vec<Passkey>) {
        let store = env.storage().persistent();
        store.set(&PASSKEYS, list);
        store.remove(&PUBLIC_KEY);
        store.remove(&WEB_AUT_CREDENTIALS);
    }
}
