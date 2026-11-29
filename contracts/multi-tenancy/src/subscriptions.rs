use crate::error::Error;
use crate::storage::{StorageKey, SubscriptionPlan, SubscriptionResource};
use soroban_sdk::{Env, String};

pub struct Subscriptions;

impl Subscriptions {
    pub fn add_update_plan(
        env: Env,
        code: String,
        name: String,
        digits: u32,
        price: u32,
        frequency: u32,
    ) -> Result<(), Error> {
        let key = StorageKey::SubscriptionPlan(code.clone());
        let storage = env.storage().persistent();

        // If a plan exists, get resources from it
        let resources = if let Some(plan) = storage.get::<_, SubscriptionPlan>(&key) {
            plan.resources
        } else {
            soroban_sdk::Map::new(&env)
        };

        let plan = SubscriptionPlan {
            name,
            digits,
            price,
            resources,
            frequency,
        };

        storage.set(&key, &plan);
        Ok(())
    }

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
        let key = StorageKey::SubscriptionPlan(code_plan);
        let storage = env.storage().persistent();

        // Get a subscription plan
        let mut plan = storage
            .get::<_, SubscriptionPlan>(&key)
            .ok_or(Error::NotFound)?;

        // Create resource
        let resource = SubscriptionResource {
            name: resource_name,
            is_renewable: resource_is_renewable,
            limit: resource_limit,
            max: resource_max,
            price: resource_price,
        };

        // Update or add resource
        plan.resources.set(resource_code, resource);

        // Save plan back
        storage.set(&key, &plan);

        Ok(())
    }

    pub fn remove_resource_from_plan(
        env: Env,
        code_resource: String,
        code_plan: String,
    ) -> Result<(), Error> {
        let key = StorageKey::SubscriptionPlan(code_plan);
        let storage = env.storage().persistent();

        // Get a subscription plan
        let mut plan = storage
            .get::<_, SubscriptionPlan>(&key)
            .ok_or(Error::NotFound)?;

        // Remove resource
        plan.resources.remove(code_resource);

        // Save plan back
        storage.set(&key, &plan);

        Ok(())
    }
}
