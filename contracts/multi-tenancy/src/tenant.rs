use crate::error::Error;
use crate::storage::StorageKey::{TenantID, TenantSub};
use crate::storage::{
    StorageKey, SubscriptionPlan, TenantInfo, TenantSubscription, LAST_TENANT,
    SHORTENER_WASM_HASH,
};
use alloc::vec;
use soroban_sdk::unwrap::UnwrapOptimized;
use soroban_sdk::{Address, Bytes, BytesN, Env, EnvBase, String, Symbol, Val};

pub struct Tenant;

impl Tenant {
    pub fn add_tenant(
        env: Env,
        tenant_id: String,
        admin: Address,
        base_url: String,
    ) -> Result<Option<Address>, Error> {
        let store = env.storage().persistent();
        // check if tenant created
        if store.has::<StorageKey>(&TenantID(tenant_id.clone())) {
            return Err(Error::AlreadyInitiated);
        }
        //let address = env.current_contract_address();
        // generate new link for tenant
        let tenant_link = Tenant::generate_tenant_link(&env);
        // check if a link registered
        // todo: how to avoid that?
        if store.has::<StorageKey>(&TenantSub(tenant_link.clone()?)) {
            env.storage().persistent().set(&LAST_TENANT, &tenant_link);
            return Ok(None);
        }
        let len1 = base_url.len() as usize;
        let len2 = tenant_link.clone()?.len() as usize;
        let mut tenant_bytes = vec![0u8; len1 + len2 + 2];
        base_url.copy_into_slice(&mut tenant_bytes[..len1]);
        tenant_bytes[len1] = 0x2F; // '/'
        tenant_link
            .clone()?
            .copy_into_slice(&mut tenant_bytes[len1 + 1..len1 + len2 + 1]);
        tenant_bytes[len1 + len2 + 1] = 0x2F; // '/'
        let tenant_base_link = String::from_bytes(&env, &tenant_bytes);
        // deploy shortener
        let wasm_hash = env
            .storage()
            .persistent()
            .get::<Symbol, BytesN<32>>(&SHORTENER_WASM_HASH)
            .ok_or(Error::NotInitiated)?;

        let mut tenant_id_bytes = vec![0u8; tenant_id.len() as usize];
        tenant_id.copy_into_slice(&mut tenant_id_bytes[..]);
        let salt = env
            .crypto()
            .sha256(&Bytes::from_slice(&env, &*tenant_id_bytes));

        let address = env
            .deployer()
            .with_current_contract(salt)
            .deploy_v2(wasm_hash, (tenant_base_link, admin.clone()));

        // save record to storage
        store.set(
            &TenantID(tenant_id.clone()),
            &TenantInfo {
                tenant_link: tenant_link.clone()?,
            },
        );
        store.set(
            &TenantSub(tenant_link.clone()?),
            &TenantSubscription {
                tenant_id: Option::from(tenant_id.clone()),
                tenant_contract: Option::from(address.clone()),
                subscription_code: None,
                discount: None,
                last_payment: None,
            },
        );
        store.set(&LAST_TENANT, &tenant_link);
        Ok(Option::from(address))
    }

    pub fn add_tenant_ext(
        env: Env,
        tenant_id: String,
        tenant_code: String,
        admin: Address,
        base_url: String,
    ) -> Result<Address, Error> {
        // check if tenant created
        if env
            .storage()
            .persistent()
            .has::<StorageKey>(&TenantID(tenant_id.clone()))
        {
            return Err(Error::AlreadyInitiated);
        }
        if env
            .storage()
            .persistent()
            .has::<StorageKey>(&TenantSub(tenant_code.clone()))
        {
            return Err(Error::AlreadyInitiated);
        }
        // generate new link for tenant
        let len1 = base_url.len() as usize;
        let len2 = tenant_code.clone().len() as usize;
        let mut tenant_bytes = vec![0u8; len1 + len2 + 2];
        base_url.copy_into_slice(&mut tenant_bytes[..len1]);
        tenant_bytes[len1] = 0x2F; // '/'
        tenant_code
            .clone()
            .copy_into_slice(&mut tenant_bytes[len1 + 1..len1 + len2 + 1]);
        tenant_bytes[len1 + len2 + 1] = 0x2F; // '/'
        let tenant_base_link = String::from_bytes(&env, &tenant_bytes);
        // deploy shortener
        let wasm_hash = env
            .storage()
            .persistent()
            .get::<Symbol, BytesN<32>>(&SHORTENER_WASM_HASH)
            .ok_or(Error::NotInitiated)?;

        let mut tenant_id_bytes = vec![0u8; tenant_id.len() as usize];
        tenant_id.copy_into_slice(&mut tenant_id_bytes[..]);
        let salt = env
            .crypto()
            .sha256(&Bytes::from_slice(&env, &*tenant_id_bytes));

        let address = env
            .deployer()
            .with_current_contract(salt)
            .deploy_v2(wasm_hash, (tenant_base_link, admin.clone()));

        // save record to storage
        env.storage().persistent().set(
            &TenantID(tenant_id.clone()),
            &TenantInfo {
                tenant_link: tenant_code.clone(),
            },
        );
        env.storage().persistent().set(
            &TenantSub(tenant_code.clone()),
            &TenantSubscription {
                tenant_id: None,
                tenant_contract: Option::from(address.clone()),
                subscription_code: None,
                discount: None,
                last_payment: None,
            },
        );
        Ok(address)
    }

    pub fn set_subscription(
        env: Env,
        tenant_link: String,
        sub_code: String,
        discount: u32,
        renew_date: u64,
    ) -> Result<(), Error> {
        let key = StorageKey::SubscriptionPlan(sub_code.clone());
        let _subscription_plan: SubscriptionPlan = env
            .storage()
            .persistent()
            .get::<_, SubscriptionPlan>(&key)
            .ok_or(Error::NotFound)?;

        // update subscription code for tenant
        let mut tenant_subscription: TenantSubscription = env
            .storage()
            .persistent()
            .get(&TenantSub(tenant_link.clone()))
            .unwrap();

        tenant_subscription.subscription_code = Some(sub_code);
        tenant_subscription.discount = Some(discount);
        tenant_subscription.last_payment = Some(renew_date);
        env.storage()
            .persistent()
            .set(&TenantSub(tenant_link), &tenant_subscription);

        Ok(())
    }

    pub fn renew_subscription(env: Env, tenant_link: String, renew_date: u64) -> Result<(), Error> {
        // get tenant contract
        let mut tenant_subscription: TenantSubscription = env
            .storage()
            .persistent()
            .get(&TenantSub(tenant_link.clone()))
            .unwrap();

        // update last payment
        tenant_subscription.last_payment = Some(renew_date);

        // save an updated contract
        env.storage()
            .persistent()
            .set(&TenantSub(tenant_link), &tenant_subscription);

        Ok(())
    }

    pub fn remove_tenant(env: Env, tenant_id: String) -> Result<(), Error> {
        // check if tenant created
        let tenant_info: TenantInfo = env
            .storage()
            .persistent()
            .get(&TenantID(tenant_id.clone()))
            .ok_or(Error::NotFound)?;

        // get values to remove contract
        if env
            .storage()
            .persistent()
            .has(&TenantID(tenant_info.tenant_link.clone()))
        {
            env.storage()
                .persistent()
                .remove(&TenantID(tenant_info.tenant_link.clone()));
        }
        // get values to remove subscription
        if env
            .storage()
            .persistent()
            .has(&TenantSub(tenant_info.tenant_link.clone()))
        {
            env.storage()
                .persistent()
                .remove(&TenantSub(tenant_info.tenant_link.clone()));
        }
        // remove from store
        env.storage().persistent().remove(&TenantID(tenant_id));
        Ok(())
    }

    fn generate_tenant_link(env: &Env) -> Result<String, Error> {
        let symbols = Bytes::from_slice(env, "abcdefghijklmnopqrstuvwxyz0123456789".as_bytes());

        let last_tenant: String = env
            .storage()
            .persistent()
            .get(&LAST_TENANT)
            .unwrap_or(String::from_str(&env, "a"));
        let mut len = last_tenant.len() as usize;
        let last_tenant_slice: &mut [u8; 12] = &mut [0u8; 12];
        env.string_copy_to_slice(
            last_tenant.to_object(),
            Val::U32_ZERO,
            last_tenant_slice[..len].as_mut(),
        )
            .unwrap_optimized();
        let mut current_string = <Bytes>::from_slice(&env, &last_tenant_slice[..len]);
        increment_string(&mut current_string, &symbols);
        len = current_string.len() as usize;
        env.bytes_copy_to_slice(
            current_string.to_object(),
            Val::U32_ZERO,
            last_tenant_slice[..len].as_mut(),
        )
            .unwrap_optimized();

        // Convert Symbol to String using the function
        let code_s = core::str::from_utf8(&last_tenant_slice[..len])
            .map_err(|_| "Failed to convert &[u8] to &str")
            .unwrap();
        let code_link = String::from_str(&env, code_s);
        Ok(code_link)
    }
}

fn increment_string(s: &mut Bytes, symbols: &Bytes) {
    let max_index = symbols.len() - 1;
    let mut increment_needed = true;
    let len = s.len();
    let mut idx = 0;

    while increment_needed && idx < len {
        if let Some(current_char) = symbols.iter().position(|c| c == s.get_unchecked(idx)) {
            if (current_char as u32) == max_index {
                s.set(idx, symbols.get_unchecked(0));
                if idx == len - 1 {
                    s.push_back(symbols.get_unchecked(0));
                }
            } else {
                s.set(idx, symbols.get_unchecked((current_char + 1) as u32));
                increment_needed = false;
            }
        }
        idx += 1;
    }
}
