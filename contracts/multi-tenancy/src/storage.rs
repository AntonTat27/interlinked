use soroban_sdk::{contracttype, symbol_short, Address, Bytes, Map, String, Symbol};

/// Admin is an admin address. Value is an Address
pub(crate) const ADMIN: Symbol = symbol_short!("Admin");

/// Shortener is a smart contract for shortener. Value is a hash of shortener smart contract
pub(crate) const SHORTENER_WASM_HASH: Symbol = symbol_short!("Shortener");

/// Tenant is a name of the last used for the tenant. Value is a Symbol
pub(crate) const LAST_TENANT: Symbol = symbol_short!("Tenant");

/// ApiKeyV1 is a first version to support API key on the base of SEP-0010.
/// Value is a map[api_key: String]ApiKeyV1
pub(crate) const APIKEY_V1: Symbol = symbol_short!("ApiKeyV1");

#[contracttype]
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TenantInfo {
    pub(crate) tenant_link: String,
}

#[contracttype]
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TenantSubscription {
    /// tenant id to find initial mapping
    pub(crate) tenant_id: Option<String>,
    /// tenant encrypted contact information
    pub(crate) tenant_contract: Option<Address>,
    /// tenant subscription if available
    pub(crate) subscription_code: Option<String>,
    /// tenant discount in % * 100, 10% will be written as 1000
    pub(crate) discount: Option<u32>,
    /// tenant last payments as unix time in sec
    pub(crate) last_payment: Option<u64>,
}

#[contracttype]
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SubscriptionResource {
    /// subscription resource name
    pub(crate) name: String,
    /// subscription resources renewable in a plan
    pub(crate) is_renewable: bool,
    /// subscription resource limit included in a plan
    pub(crate) limit: u32,
    /// subscription resource max available in a plan
    pub(crate) max: u32,
    /// subscription resource price * 100 for over limit in a plan,
    /// if price 0.01$ will be written as 1
    pub(crate) price: u32,
}

#[contracttype]
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SubscriptionPlan {
    /// subscription plan name
    pub(crate) name: String,
    /// subscription digits that used for price usually 2
    pub(crate) digits: u32,
    /// subscription plan price * 100, if price 15$ and digits is 2 then will be written as 1500
    pub(crate) price: u32,
    /// subscription plan resources map
    pub(crate) resources: soroban_sdk::Map<String, SubscriptionResource>,
    /// frequency in days
    pub(crate) frequency: u32,
}

#[contracttype]
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ApiKeyV1 {
    pub(crate) access: u32,
    pub(crate) ttl: u32, // in ms
    pub(crate) attributes: Option<Map<Symbol, Bytes>>
}

#[contracttype]
pub enum StorageKey {
    /// Tenant is a hash of email used by a tenant for registration. Value is TenantInfo.
    TenantID(String),
    /// TenantSubscription is id from the link to map tenant to subscription information.
    /// Value is TenantSubscription.
    TenantSub(String),
    /// Subscription plan is a code of subscription plan definition. Value is a SubscriptionPlan.
    SubscriptionPlan(String),
}
