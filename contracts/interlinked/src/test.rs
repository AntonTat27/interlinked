#![cfg(test)]
extern crate std;

use crate::base64_url;
use crate::contract::{LinkShortener, LinkShortenerClient};
use crate::custom_account::Signature;
use crate::error::Error;
use crate::storage::{PUBLIC_KEY, WEB_AUT_CREDENTIALS};
use p256::ecdsa::signature::hazmat::PrehashSigner;
use p256::ecdsa::SigningKey;
use soroban_sdk::testutils::{Address as _, EnvTestConfig, MockAuth, MockAuthInvoke};
use soroban_sdk::{vec, Address, Bytes, BytesN, Env, IntoVal, String, Vec};

fn setup() -> (Env, Address, Address) {
    let env = Env::new_with_config(EnvTestConfig {
        capture_snapshot_at_drop: false,
    });
    let admin = Address::generate(&env);
    let base_url = String::from_str(&env, "https://inl.one/a/");
    let id = env.register(LinkShortener, (base_url, admin.clone()));
    (env, id, admin)
}

fn text(env: &Env, value: &str) -> String {
    String::from_str(env, value)
}

fn signing_key(seed: u8) -> SigningKey {
    SigningKey::from_slice(&[seed; 32]).unwrap()
}

fn public_key(env: &Env, seed: u8) -> BytesN<65> {
    let point = signing_key(seed).verifying_key().to_encoded_point(false);
    BytesN::from_array(env, point.as_bytes().try_into().unwrap())
}

fn hash(env: &Env, n: u8) -> BytesN<32> {
    BytesN::from_array(env, &[n; 32])
}

/// The smallest contract code the ledger accepts: it has no functions. It stands
/// in for a new version, so that an upgrade by the admin really goes through.
fn new_code(env: &Env) -> BytesN<32> {
    let wasm = b"\0asm\x01\0\0\0\x00\x1e\x11contractenvmetav0\0\0\0\0\0\0\0\x16\0\0\0\0";
    env.deployer()
        .upload_contract_wasm(Bytes::from_slice(env, wasm))
}

/// The zero point of each curve. With it in every place the proof check holds, so
/// a gated link can be opened here without making a real proof.
fn zero_g1(env: &Env) -> BytesN<96> {
    let mut point = [0u8; 96];
    point[0] = 0x40;
    BytesN::from_array(env, &point)
}

fn zero_g2(env: &Env) -> BytesN<192> {
    let mut point = [0u8; 192];
    point[0] = 0x40;
    BytesN::from_array(env, &point)
}

/// Calls `set_verifying_key`, or its `try_` form, with a key that accepts the
/// zero proof.
macro_rules! set_zero_key {
    ($env:expr, $client:ident . $function:ident) => {
        $client.$function(
            &text($env, "key"),
            &zero_g1($env),
            &zero_g2($env),
            &zero_g2($env),
            &zero_g2($env),
            &vec![$env, zero_g1($env), zero_g1($env)],
            &0,
            &None,
            &None,
            &None,
        )
    };
}

/// A signature the way a browser makes one for a passkey.
fn sign(env: &Env, seed: u8, named: u8, payload: &[u8; 32]) -> Signature {
    let mut challenge = [b'_'; 43];
    base64_url::encode(&mut challenge, payload);
    let json = std::format!(
        "{{\"type\":\"webauthn.get\",\"challenge\":\"{}\"}}",
        core::str::from_utf8(&challenge).unwrap()
    );
    let client_data_json = Bytes::from_slice(env, json.as_bytes());
    let authenticator_data = Bytes::from_slice(env, &[7u8; 37]);

    let mut message = authenticator_data.clone();
    message.extend_from_array(&env.crypto().sha256(&client_data_json).to_array());
    let digest = env.crypto().sha256(&message).to_array();
    let signature: p256::ecdsa::Signature = signing_key(seed).sign_prehash(&digest).unwrap();
    // the ledger accepts only the low half of the possible s values
    let signature = signature.normalize_s().unwrap_or(signature);

    Signature {
        authenticator_data,
        client_data_json,
        public_key: public_key(env, named),
        signature: BytesN::from_array(env, signature.to_bytes().as_slice().try_into().unwrap()),
    }
}

fn check_auth(env: &Env, id: &Address, signature: Signature) -> bool {
    let payload = BytesN::from_array(env, &[9u8; 32]);
    env.try_invoke_contract_check_auth::<Error>(id, &payload, signature.into_val(env), &vec![env])
        .is_ok()
}

#[test]
fn a_stranger_cannot_change_anything() {
    let (env, id, _admin) = setup();
    let client = LinkShortenerClient::new(&env, &id);
    env.mock_all_auths();
    client.set_web_auth_credentials(&public_key(&env, 1), &text(&env, "one"));
    client.set_recovery_codes(&vec![&env, hash(&env, 1)]);
    client.shortened(&text(&env, "https://example.com"), &text(&env, "link"));
    set_zero_key!(&env, client.set_verifying_key);
    client.create_gated_link(
        &text(&env, "https://example.com/gated"),
        &text(&env, "link"),
        &hash(&env, 0),
        &text(&env, "key"),
    );
    let code_of_new_version = new_code(&env);
    // from here on nothing is authorised
    env.set_auths(&[]);

    let url = text(&env, "https://attacker.example");
    let kind = text(&env, "link");
    let code = text(&env, "b");
    let key = public_key(&env, 2);
    let creds = text(&env, "stranger");
    let stranger = Address::generate(&env);
    let salt = Bytes::from_slice(&env, b"salt");

    assert!(client.try_set_admin(&stranger).is_err());
    assert!(client.try_set_web_auth_credentials(&key, &creds).is_err());
    assert!(client.try_add_passkey(&key, &creds).is_err());
    assert!(client.try_remove_passkey(&public_key(&env, 1)).is_err());
    assert!(client.try_set_recovery_codes(&Vec::new(&env)).is_err());
    assert!(client
        .try_recover_with_code(&hash(&env, 1), &key, &creds, &None)
        .is_err());
    assert!(client.try_shortened(&url, &kind).is_err());
    assert!(client.try_shortened_ext(&url, &code, &kind).is_err());
    assert!(client.try_temporary_link(&url, &kind).is_err());
    assert!(client.try_init_disposable_link(&salt, &3, &kind).is_err());
    assert!(client.try_disposable_link(&code, &url).is_err());
    assert!(client.try_resolve_disposable_link(&code, &salt).is_err());
    assert!(client
        .try_create_gated_link(&url, &kind, &hash(&env, 0), &kind)
        .is_err());
    assert!(client
        .try_resolve_gated_link(
            &text(&env, "!b"),
            &zero_g1(&env),
            &zero_g2(&env),
            &zero_g1(&env),
            &vec![&env, hash(&env, 0)],
        )
        .is_err());
    assert!(set_zero_key!(&env, client.try_set_verifying_key).is_err());
    assert!(client.try_delete_link(&code).is_err());
    assert!(client.try_extend_link_ttl(&code, &1, &1).is_err());
    assert!(client.try_set_api_key_v1(&kind, &255, &1).is_err());
    assert!(client.try_delete_api_key_v1(&kind).is_err());
    assert!(client.try_upgrade(&code_of_new_version).is_err());

    // nothing changed
    let passkeys = client.passkeys();
    assert_eq!(passkeys.len(), 1);
    assert_eq!(passkeys.get(0).unwrap().public_key, public_key(&env, 1));
    assert_eq!(client.recovery_codes_left(), 1);
}

#[test]
fn a_strangers_signature_is_not_the_admins() {
    let (env, id, admin) = setup();
    let client = LinkShortenerClient::new(&env, &id);
    let stranger = Address::generate(&env);
    let key = public_key(&env, 1);
    let creds = text(&env, "one");

    for (signer, allowed) in [(&stranger, false), (&admin, true)] {
        let result = client
            .mock_auths(&[MockAuth {
                address: signer,
                invoke: &MockAuthInvoke {
                    contract: &id,
                    fn_name: "set_web_auth_credentials",
                    args: (key.clone(), creds.clone()).into_val(&env),
                    sub_invokes: &[],
                },
            }])
            .try_set_web_auth_credentials(&key, &creds);
        assert_eq!(result.is_ok(), allowed);
    }
}

#[test]
fn every_change_asks_for_the_admin() {
    let (env, id, admin) = setup();
    let client = LinkShortenerClient::new(&env, &id);
    env.mock_all_auths();
    let url = text(&env, "https://example.com");
    let kind = text(&env, "link");

    macro_rules! asks_admin {
        ($call:expr) => {{
            $call;
            let auths = env.auths();
            assert_eq!(auths.len(), 1, "{}", stringify!($call));
            assert_eq!(auths[0].0, admin, "{}", stringify!($call));
        }};
    }

    asks_admin!(client.set_web_auth_credentials(&public_key(&env, 1), &kind));
    asks_admin!(client.add_passkey(&public_key(&env, 2), &kind));
    asks_admin!(client.set_recovery_codes(&vec![&env, hash(&env, 1)]));
    asks_admin!(client.recover_with_code(&hash(&env, 1), &public_key(&env, 3), &kind, &None));
    asks_admin!(client.remove_passkey(&public_key(&env, 3)));
    asks_admin!(client.shortened(&url, &kind));
    asks_admin!(client.shortened_ext(&url, &text(&env, "mine"), &kind));
    asks_admin!(client.temporary_link(&url, &kind));
    asks_admin!(client.extend_link_ttl(&text(&env, "mine"), &10, &10));
    asks_admin!(client.delete_link(&text(&env, "mine")));
    asks_admin!(client.set_api_key_v1(&kind, &255, &1));
    asks_admin!(client.delete_api_key_v1(&kind));

    let salt = Bytes::from_slice(&env, b"salt");
    let (_, code) = client.init_disposable_link(&salt, &3, &kind);
    assert_eq!(env.auths()[0].0, admin);
    asks_admin!(client.disposable_link(&code, &url));
    asks_admin!(client.resolve_disposable_link(&code, &salt));

    asks_admin!(set_zero_key!(&env, client.set_verifying_key));
    asks_admin!(client.create_gated_link(&url, &kind, &hash(&env, 0), &text(&env, "key")));
    asks_admin!(client.resolve_gated_link(
        &text(&env, "!b"),
        &zero_g1(&env),
        &zero_g2(&env),
        &zero_g1(&env),
        &vec![&env, hash(&env, 0)]
    ));

    let next = Address::generate(&env);
    asks_admin!(client.set_admin(&next));
    // the old admin no longer counts
    client.shortened(&url, &kind);
    assert_eq!(env.auths()[0].0, next);

    // last, because the new code replaces the contract's functions
    let code_of_new_version = new_code(&env);
    client.upgrade(&code_of_new_version);
    assert_eq!(env.auths()[0].0, next);
}

#[test]
fn the_first_passkey_is_saved_only_once() {
    let (env, id, _admin) = setup();
    let client = LinkShortenerClient::new(&env, &id);
    env.mock_all_auths();
    let creds = text(&env, "creds");

    assert_eq!(
        client.try_add_passkey(&public_key(&env, 1), &creds),
        Err(Ok(Error::NotInitiated))
    );
    assert_eq!(
        client.try_set_recovery_codes(&vec![&env, hash(&env, 1)]),
        Err(Ok(Error::NotInitiated))
    );
    client.set_web_auth_credentials(&public_key(&env, 1), &creds);
    assert_eq!(
        client.try_set_web_auth_credentials(&public_key(&env, 2), &creds),
        Err(Ok(Error::AlreadyInitiated))
    );
    assert_eq!(client.passkeys().len(), 1);
}

#[test]
fn an_account_holds_up_to_five_passkeys_and_keeps_one() {
    let (env, id, _admin) = setup();
    let client = LinkShortenerClient::new(&env, &id);
    env.mock_all_auths();
    let creds = text(&env, "creds");

    client.set_web_auth_credentials(&public_key(&env, 1), &creds);
    for seed in 2..=5 {
        client.add_passkey(&public_key(&env, seed), &creds);
    }
    assert_eq!(client.passkeys().len(), 5);
    assert_eq!(
        client.try_add_passkey(&public_key(&env, 6), &creds),
        Err(Ok(Error::TooManyPasskeys))
    );
    assert_eq!(
        client.try_add_passkey(&public_key(&env, 2), &creds),
        Err(Ok(Error::PasskeyExists))
    );
    assert_eq!(
        client.try_remove_passkey(&public_key(&env, 9)),
        Err(Ok(Error::PasskeyNotFound))
    );
    for seed in 1..=4 {
        client.remove_passkey(&public_key(&env, seed));
    }
    assert_eq!(
        client.try_remove_passkey(&public_key(&env, 5)),
        Err(Ok(Error::LastPasskey))
    );
    assert_eq!(client.passkeys().len(), 1);
    // removing the first passkey does not open the "first passkey" door again
    assert_eq!(
        client.try_set_web_auth_credentials(&public_key(&env, 1), &creds),
        Err(Ok(Error::AlreadyInitiated))
    );
}

#[test]
fn a_recovery_code_works_once() {
    let (env, id, _admin) = setup();
    let client = LinkShortenerClient::new(&env, &id);
    env.mock_all_auths();
    let creds = text(&env, "creds");
    client.set_web_auth_credentials(&public_key(&env, 1), &creds);

    let mut codes = Vec::new(&env);
    for n in 0..11 {
        codes.push_back(hash(&env, n));
    }
    assert_eq!(
        client.try_set_recovery_codes(&codes),
        Err(Ok(Error::TooManyRecoveryCodes))
    );
    client.set_recovery_codes(&vec![&env, hash(&env, 1), hash(&env, 2), hash(&env, 2)]);

    assert_eq!(
        client.try_recover_with_code(&hash(&env, 3), &public_key(&env, 2), &creds, &None),
        Err(Ok(Error::UnknownRecoveryCode))
    );
    client.recover_with_code(&hash(&env, 1), &public_key(&env, 2), &creds, &None);
    assert_eq!(client.passkeys().len(), 2);
    assert_eq!(client.recovery_codes_left(), 2);
    assert_eq!(
        client.try_recover_with_code(&hash(&env, 1), &public_key(&env, 3), &creds, &None),
        Err(Ok(Error::UnknownRecoveryCode))
    );
    // a code given twice is used up completely
    client.recover_with_code(&hash(&env, 2), &public_key(&env, 3), &creds, &None);
    assert_eq!(client.recovery_codes_left(), 0);
}

#[test]
fn a_full_account_is_recovered_by_replacing_a_passkey() {
    let (env, id, _admin) = setup();
    let client = LinkShortenerClient::new(&env, &id);
    env.mock_all_auths();
    let creds = text(&env, "creds");
    client.set_web_auth_credentials(&public_key(&env, 1), &creds);
    for seed in 2..=5 {
        client.add_passkey(&public_key(&env, seed), &creds);
    }
    client.set_recovery_codes(&vec![&env, hash(&env, 1)]);

    // a failed recovery must not use up the code
    assert_eq!(
        client.try_recover_with_code(&hash(&env, 1), &public_key(&env, 6), &creds, &None),
        Err(Ok(Error::TooManyPasskeys))
    );
    assert_eq!(client.recovery_codes_left(), 1);

    client.recover_with_code(
        &hash(&env, 1),
        &public_key(&env, 6),
        &creds,
        &Some(public_key(&env, 1)),
    );
    let passkeys = client.passkeys();
    assert_eq!(passkeys.len(), 5);
    assert!(passkeys.iter().all(|p| p.public_key != public_key(&env, 1)));
    assert_eq!(client.recovery_codes_left(), 0);
}

#[test]
fn any_passkey_of_the_account_signs_and_no_other() {
    let (env, id, _admin) = setup();
    let client = LinkShortenerClient::new(&env, &id);
    env.mock_all_auths();
    let payload = [9u8; 32];
    assert!(!check_auth(&env, &id, sign(&env, 1, 1, &payload)));

    client.set_web_auth_credentials(&public_key(&env, 1), &text(&env, "one"));
    client.add_passkey(&public_key(&env, 2), &text(&env, "two"));

    assert!(check_auth(&env, &id, sign(&env, 1, 1, &payload)));
    assert!(check_auth(&env, &id, sign(&env, 2, 2, &payload)));
    // a key that is not on the account
    assert!(!check_auth(&env, &id, sign(&env, 3, 3, &payload)));
    // a stranger's signature that names one of the account's keys
    assert!(!check_auth(&env, &id, sign(&env, 3, 1, &payload)));
    // a signature over something else
    assert!(!check_auth(&env, &id, sign(&env, 1, 1, &[8u8; 32])));

    client.remove_passkey(&public_key(&env, 1));
    assert!(!check_auth(&env, &id, sign(&env, 1, 1, &payload)));
    assert!(check_auth(&env, &id, sign(&env, 2, 2, &payload)));
}

#[test]
fn an_account_saved_the_old_way_still_works() {
    let (env, id, _admin) = setup();
    let client = LinkShortenerClient::new(&env, &id);
    env.mock_all_auths();
    env.as_contract(&id, || {
        let store = env.storage().persistent();
        store.set(&PUBLIC_KEY, &public_key(&env, 1));
        store.set(&WEB_AUT_CREDENTIALS, &text(&env, "old"));
    });

    let passkeys = client.passkeys();
    assert_eq!(passkeys.len(), 1);
    assert_eq!(passkeys.get(0).unwrap().credential, text(&env, "old"));
    assert!(check_auth(&env, &id, sign(&env, 1, 1, &[9u8; 32])));
    assert_eq!(
        client.try_set_web_auth_credentials(&public_key(&env, 2), &text(&env, "new")),
        Err(Ok(Error::AlreadyInitiated))
    );

    client.add_passkey(&public_key(&env, 2), &text(&env, "new"));
    assert_eq!(client.passkeys().len(), 2);
    env.as_contract(&id, || {
        assert!(!env.storage().persistent().has(&PUBLIC_KEY));
        assert!(!env.storage().persistent().has(&WEB_AUT_CREDENTIALS));
    });
    assert!(check_auth(&env, &id, sign(&env, 1, 1, &[9u8; 32])));
}

#[test]
fn anyone_may_keep_a_new_account_alive() {
    let (env, id, _admin) = setup();
    let client = LinkShortenerClient::new(&env, &id);
    client.extend_ttl();
    assert!(env.auths().is_empty());
}
