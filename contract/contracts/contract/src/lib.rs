#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Symbol, String};

// Define keys for storage using Symbols (efficient strings < 10 chars)
const DATA_KEY: Symbol = symbol_short!("DATA");
const ADMIN_KEY: Symbol = symbol_short!("ADMIN");

#[contract]
pub struct TripleXContract;

#[contractimpl]
impl TripleXContract {
    /// Initializes the contract with an admin address.
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().has(&ADMIN_KEY) {
            panic!("Already initialized");
        }
        env.storage().instance().set(&ADMIN_KEY, &admin);
    }

    /// Sets the value "XXX". Only the admin can call this.
    pub fn set_value(env: Env, admin: Address, new_value: String) {
        // 1. Verify the caller is the admin
        admin.require_auth();
        
        let stored_admin: Address = env.storage().instance().get(&ADMIN_KEY).unwrap();
        if admin != stored_admin {
            panic!("Not authorized");
        }

        // 2. Store the data in "Instance" storage (persists with the contract)
        env.storage().instance().set(&DATA_KEY, &new_value);
    }

    /// Returns the current stored value.
    pub fn get_value(env: Env) -> String {
        env.storage()
            .instance()
            .get(&DATA_KEY)
            .unwrap_or_else(|| String::from_str(&env, "No value set"))
    }
}