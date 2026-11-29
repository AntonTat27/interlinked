use crate::error::Error;
use crate::storage::ADMIN;
use soroban_sdk::{panic_with_error, Address, Env};

/// Stops the call unless the stored admin has authorised it.
pub(crate) fn require_admin(env: &Env) {
    let admin: Address = match env.storage().persistent().get(&ADMIN) {
        Some(admin) => admin,
        None => panic_with_error!(env, Error::NotInitiated),
    };
    admin.require_auth();
}
