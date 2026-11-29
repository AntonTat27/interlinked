#![cfg(test)]

// Creating a tenant deploys the tenant contract. Its real code is built with a
// newer SDK than this one, so a small stand-in is deployed here.

use crate::contract::{MultiTenancy, MultiTenancyClient};
use crate::storage::StorageKey::{TenantID, TenantSub};
use crate::storage::{TenantInfo, TenantSubscription};
use soroban_sdk::testutils::{Address as _, EnvTestConfig, MockAuth, MockAuthInvoke};
use soroban_sdk::{Address, Bytes, BytesN, Env, IntoVal, String};

/// Contract code that has only a constructor taking two values, which is what the
/// registry gives a new tenant contract.
fn stand_in_code(env: &Env) -> BytesN<32> {
    let wasm = b"\0asm\x01\0\0\0\
        \x01\x07\x01\x60\x02\x7e\x7e\x01\x7e\
        \x03\x02\x01\x00\
        \x07\x11\x01\x0d__constructor\x00\x00\
        \x0a\x06\x01\x04\x00\x42\x02\x0b\
        \x00\x1e\x11contractenvmetav0\0\0\0\0\0\0\0\x16\0\0\0\0";
    env.deployer()
        .upload_contract_wasm(Bytes::from_slice(env, wasm))
}

fn setup() -> (Env, Address, Address) {
    let env = Env::new_with_config(EnvTestConfig {
        capture_snapshot_at_drop: false,
    });
    let admin = Address::generate(&env);
    let wasm_hash = stand_in_code(&env);
    let id = env.register(MultiTenancy, (wasm_hash, admin.clone()));
    (env, id, admin)
}

fn text(env: &Env, value: &str) -> String {
    String::from_str(env, value)
}

/// Writes the records a created tenant leaves behind.
fn add_tenant_records(env: &Env, id: &Address) {
    env.as_contract(id, || {
        let store = env.storage().persistent();
        store.set(
            &TenantID(text(env, "tenant")),
            &TenantInfo {
                tenant_link: text(env, "b"),
            },
        );
        store.set(
            &TenantSub(text(env, "b")),
            &TenantSubscription {
                tenant_id: Some(text(env, "tenant")),
                tenant_contract: None,
                subscription_code: None,
                discount: None,
                last_payment: None,
            },
        );
    });
}

#[test]
fn a_stranger_cannot_change_anything() {
    let (env, id, _admin) = setup();
    let client = MultiTenancyClient::new(&env, &id);
    add_tenant_records(&env, &id);
    env.mock_all_auths();
    client.add_update_plan(&text(&env, "s1"), &text(&env, "base"), &2, &500, &30);
    // from here on nothing is authorised
    env.set_auths(&[]);

    let name = text(&env, "tenant");
    let link = text(&env, "b");
    let plan = text(&env, "s1");
    let url = text(&env, "https://attacker.example");
    let stranger = Address::generate(&env);
    let code = stand_in_code(&env);

    assert!(client.try_set_admin(&stranger).is_err());
    assert!(client
        .try_add_tenant(&text(&env, "second"), &stranger, &url)
        .is_err());
    assert!(client
        .try_add_tenant_ext(&text(&env, "third"), &text(&env, "ext"), &stranger, &url)
        .is_err());
    assert!(client.try_set_subscription(&link, &plan, &100, &0).is_err());
    assert!(client.try_renew_subscription(&link, &0).is_err());
    assert!(client.try_remove_tenant(&name).is_err());
    assert!(client
        .try_add_update_plan(&plan, &url, &2, &0, &30)
        .is_err());
    assert!(client
        .try_add_update_resources(&plan, &plan, &url, &true, &1, &1, &0)
        .is_err());
    assert!(client.try_remove_resource_from_plan(&plan, &plan).is_err());
    assert!(client.try_set_api_key_v1(&url, &255, &1).is_err());
    assert!(client.try_delete_api_key_v1(&url).is_err());
    assert!(client.try_upgrade(&code).is_err());

    // the tenant is still there
    env.as_contract(&id, || {
        assert!(env.storage().persistent().has(&TenantID(name.clone())));
        assert!(env.storage().persistent().has(&TenantSub(link.clone())));
    });
}

#[test]
fn every_change_asks_for_the_admin() {
    let (env, id, admin) = setup();
    let client = MultiTenancyClient::new(&env, &id);
    add_tenant_records(&env, &id);
    env.mock_all_auths();
    let plan = text(&env, "s1");
    let resource = text(&env, "r1");
    let link = text(&env, "b");
    let key = text(&env, "key");

    macro_rules! asks_admin {
        ($call:expr) => {{
            $call;
            let auths = env.auths();
            assert_eq!(auths.len(), 1, "{}", stringify!($call));
            assert_eq!(auths[0].0, admin, "{}", stringify!($call));
        }};
    }

    asks_admin!(client.add_update_plan(&plan, &key, &2, &500, &30));
    asks_admin!(client.add_update_resources(&plan, &resource, &key, &false, &5, &30, &10));
    asks_admin!(client.remove_resource_from_plan(&resource, &plan));
    asks_admin!(client.set_subscription(&link, &plan, &0, &0));
    asks_admin!(client.renew_subscription(&link, &1));
    asks_admin!(client.set_api_key_v1(&key, &255, &1));
    asks_admin!(client.delete_api_key_v1(&key));
    asks_admin!(client.remove_tenant(&text(&env, "tenant")));

    let owner = Address::generate(&env);
    let base = text(&env, "https://inl.one");
    asks_admin!(client.add_tenant_ext(&text(&env, "third"), &text(&env, "ext"), &owner, &base));
    asks_admin!(client.add_tenant(&text(&env, "second"), &owner, &base));
    env.as_contract(&id, || {
        let store = env.storage().persistent();
        assert!(store.has(&TenantID(text(&env, "second"))));
        assert!(store.has(&TenantID(text(&env, "third"))));
    });

    let next = Address::generate(&env);
    asks_admin!(client.set_admin(&next));
    // the old admin no longer counts
    client.set_api_key_v1(&key, &255, &1);
    assert_eq!(env.auths()[0].0, next);

    // last, because the new code replaces the contract's functions
    let code = stand_in_code(&env);
    client.upgrade(&code);
    assert_eq!(env.auths()[0].0, next);
}

#[test]
fn a_strangers_signature_is_not_the_admins() {
    let (env, id, admin) = setup();
    let client = MultiTenancyClient::new(&env, &id);
    let stranger = Address::generate(&env);
    let key = text(&env, "key");

    for (signer, allowed) in [(&stranger, false), (&admin, true)] {
        let result = client
            .mock_auths(&[MockAuth {
                address: signer,
                invoke: &MockAuthInvoke {
                    contract: &id,
                    fn_name: "set_api_key_v1",
                    args: (key.clone(), 255u32, 1u32).into_val(&env),
                    sub_invokes: &[],
                },
            }])
            .try_set_api_key_v1(&key, &255, &1);
        assert_eq!(result.is_ok(), allowed);
    }
}

#[test]
fn a_new_registry_can_be_kept_alive() {
    let (env, id, _admin) = setup();
    // there is no tenant yet
    MultiTenancyClient::new(&env, &id).extend_ttl();
}
