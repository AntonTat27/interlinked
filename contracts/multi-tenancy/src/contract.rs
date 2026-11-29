use crate::admin::require_admin;
use crate::api_key::ApiKey;
use crate::error::Error;
use crate::storage::StorageKey::{SubscriptionPlan, TenantID, TenantSub};
use crate::storage::{ADMIN, APIKEY_V1, LAST_TENANT, SHORTENER_WASM_HASH};
use crate::subscriptions::Subscriptions;
use crate::tenant::Tenant;
use crate::upgrade::UpgradeableContract;
use soroban_sdk::{contract, contractimpl, Address, BytesN, Env, String};

#[contract]
pub struct MultiTenancy;

#[contractimpl]
impl MultiTenancy {
    pub fn __constructor(env: Env, wasm_hash: BytesN<32>, admin: Address) {
        env.storage()
            .persistent()
            .set(&SHORTENER_WASM_HASH, &wasm_hash);
        env.storage().persistent().set(&ADMIN, &admin);
    }

    /// Add new tenant
    /// Hands the registry to another admin. Admin only.
    pub fn set_admin(env: Env, admin: Address) {
        require_admin(&env);
        env.storage().persistent().set(&ADMIN, &admin);
    }

    pub fn add_tenant(
        env: Env,
        tenant_id: String,
        admin: Address,
        base_url: String,
    ) -> Result<Option<Address>, Error> {
        require_admin(&env);
        Tenant::add_tenant(env, tenant_id, admin, base_url)
    }

    /// Add new tenant
    pub fn add_tenant_ext(
        env: Env,
        tenant_id: String,
        tenant_code: String,
        admin: Address,
        base_url: String,
    ) -> Result<Address, Error> {
        require_admin(&env);
        Tenant::add_tenant_ext(env, tenant_id, tenant_code, admin, base_url)
    }

    /// Set a subscription for a tenant
    pub fn set_subscription(
        env: Env,
        tenant_link: String,
        sub_code: String,
        discount: u32,
        renew_date: u64,
    ) -> Result<(), Error> {
        require_admin(&env);
        Tenant::set_subscription(env, tenant_link, sub_code, discount, renew_date)
    }

    /// Renew a subscription for a tenant
    /// renew_date is the time of subscription renewal in unix time second
    pub fn renew_subscription(env: Env, tenant_link: String, renew_date: u64) -> Result<(), Error> {
        require_admin(&env);
        Tenant::renew_subscription(env, tenant_link, renew_date)
    }

    /// Remove tenant
    pub fn remove_tenant(env: Env, tenant_id: String) -> Result<(), Error> {
        require_admin(&env);
        Tenant::remove_tenant(env, tenant_id)
    }

    // Subscriptions
    /// Add or update a subscription plan
    pub fn add_update_plan(
        env: Env,
        code: String,
        name: String,
        digits: u32,
        price: u32,
        frequency: u32,
    ) -> Result<(), Error> {
        require_admin(&env);
        Subscriptions::add_update_plan(env, code, name, digits, price, frequency)
    }
    /// Add or update a resource in a subscription plan
    pub fn add_update_resources(
        env: Env,
        code_plan: String,
        resource_code: String,
        resource_name: String,
        // subscription resources renewable in a plan
        resource_is_renewable: bool,
        // subscription resource limit included in a plan
        resource_limit: u32,
        // subscription resource max available in a plan
        resource_max: u32,
        // subscription resource price for over limit in a plan
        resource_price: u32,
    ) -> Result<(), Error> {
        require_admin(&env);
        Subscriptions::add_update_resources(
            env,
            code_plan,
            resource_code,
            resource_name,
            resource_is_renewable,
            resource_limit,
            resource_max,
            resource_price,
        )
    }
    /// Remove a resource from a subscription plan
    pub fn remove_resource_from_plan(
        env: Env,
        code_resource: String,
        code_plan: String,
    ) -> Result<(), Error> {
        require_admin(&env);
        Subscriptions::remove_resource_from_plan(env, code_resource, code_plan)
    }

    pub fn extend_ttl(env: Env) {
        let max_ttl = env.storage().max_ttl();
        env.storage().instance().extend_ttl(max_ttl - 1, max_ttl);
        env.storage()
            .persistent()
            .extend_ttl(&ADMIN, max_ttl - 1, max_ttl);
        env.storage()
            .persistent()
            .extend_ttl(&SHORTENER_WASM_HASH, max_ttl - 1, max_ttl);
        if env.storage().persistent().has(&LAST_TENANT) {
            env.storage()
                .persistent()
                .extend_ttl(&LAST_TENANT, max_ttl - 1, max_ttl);
        }
        if env.storage().persistent().has(&APIKEY_V1) {
            env.storage()
                .persistent()
                .extend_ttl(&APIKEY_V1, max_ttl - 1, max_ttl);
        }
    }
    pub fn extend_tenant_id_ttl(env: Env, tenant_id: String) {
        let max_ttl = env.storage().max_ttl();
        env.storage()
            .persistent()
            .extend_ttl(&TenantID(tenant_id), max_ttl - 1, max_ttl);
    }
    pub fn extend_tenant_code_ttl(env: Env, tenant_code: String) {
        let max_ttl = env.storage().max_ttl();
        env.storage().persistent().extend_ttl(
            &TenantSub(tenant_code.clone()),
            max_ttl - 1,
            max_ttl,
        );
    }
    pub fn extend_subscription_plan_ttl(env: Env, code: String) {
        let max_ttl = env.storage().max_ttl();

        env.storage()
            .persistent()
            .extend_ttl(&SubscriptionPlan(code), max_ttl - 1, max_ttl);
    }

    /// Set API Key V1 that is a client address from Sep0010 standard
    pub fn set_api_key_v1(env: Env, key: String, access :u32, ttl: u32) -> Result<(), Error> {
        require_admin(&env);
        ApiKey::set_api_key_v1(env, key, access, ttl)
    }

    /// Delete API key V1 that is a client address from Sep0010 standard
    pub fn delete_api_key_v1(env: Env, key: String) -> Result<(), Error> {
        require_admin(&env);
        ApiKey::delete_api_key_v1(env, key)
    }
    
    /// Upgrade smart contract
    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) {
        require_admin(&env);
        UpgradeableContract::upgrade(env, new_wasm_hash)
    }

    /// Version build
    pub fn version_build(env: Env) -> String {
        UpgradeableContract::version_build(env)
    }

    /// Version
    pub fn version() -> u32 {
        UpgradeableContract::version()
    }
}
