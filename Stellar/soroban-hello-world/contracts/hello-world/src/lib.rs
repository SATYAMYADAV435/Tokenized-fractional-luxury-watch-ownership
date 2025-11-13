#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to store luxury watch details
#[contracttype]
#[derive(Clone)]
pub struct LuxuryWatch {
    pub watch_id: u64,
    pub brand: String,
    pub model: String,
    pub total_value: u64,      // Total value in stroops
    pub total_tokens: u64,     // Total fractional tokens issued
    pub tokens_sold: u64,      // Number of tokens already sold
    pub owner: Address,        // Original owner who tokenized the watch
    pub is_active: bool,       // Whether the watch is still available for tokenization
}

// Mapping for watch ID to Watch details
#[contracttype]
pub enum WatchBook {
    Watch(u64)
}

// Mapping for tracking token ownership: (watch_id, owner_address) -> token_count
#[contracttype]
pub enum TokenOwnership {
    Ownership(u64, Address)
}

// Counter for watch IDs
const WATCH_COUNT: Symbol = symbol_short!("W_COUNT");

#[contract]
pub struct LuxuryWatchContract;

#[contractimpl]
impl LuxuryWatchContract {

    // Function 1: Tokenize a luxury watch
    pub fn tokenize_watch(
        env: Env, 
        owner: Address,
        brand: String, 
        model: String, 
        total_value: u64,
        total_tokens: u64
    ) -> u64 {
        // Authenticate the owner
        owner.require_auth();
        
        // Get and increment watch counter
        let mut watch_count: u64 = env.storage().instance().get(&WATCH_COUNT).unwrap_or(0);
        watch_count += 1;
        
        // Create new watch record
        let new_watch = LuxuryWatch {
            watch_id: watch_count,
            brand,
            model,
            total_value,
            total_tokens,
            tokens_sold: 0,
            owner: owner.clone(),
            is_active: true,
        };
        
        // Store the watch
        env.storage().instance().set(&WatchBook::Watch(watch_count), &new_watch);
        env.storage().instance().set(&WATCH_COUNT, &watch_count);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Watch tokenized with ID: {}", watch_count);
        
        watch_count
    }

    // Function 2: Purchase fractional tokens of a watch
    pub fn purchase_tokens(
        env: Env,
        buyer: Address,
        watch_id: u64,
        token_amount: u64
    ) {
        // Authenticate the buyer
        buyer.require_auth();
        
        // Get watch details
        let mut watch = Self::view_watch(env.clone(), watch_id);
        
        // Validate purchase
        if !watch.is_active {
            log!(&env, "Watch is not active for token sales");
            panic!("Watch is not active");
        }
        
        if watch.tokens_sold + token_amount > watch.total_tokens {
            log!(&env, "Not enough tokens available");
            panic!("Insufficient tokens available");
        }
        
        // Update token ownership
        let ownership_key = TokenOwnership::Ownership(watch_id, buyer.clone());
        let current_tokens: u64 = env.storage().instance().get(&ownership_key).unwrap_or(0);
        let new_token_count = current_tokens + token_amount;
        
        env.storage().instance().set(&ownership_key, &new_token_count);
        
        // Update watch record
        watch.tokens_sold += token_amount;
        env.storage().instance().set(&WatchBook::Watch(watch_id), &watch);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Buyer: {} purchased {} tokens of Watch ID: {}", buyer, token_amount, watch_id);
    }

    // Function 3: View watch details
    pub fn view_watch(env: Env, watch_id: u64) -> LuxuryWatch {
        let key = WatchBook::Watch(watch_id);
        
        env.storage().instance().get(&key).unwrap_or(LuxuryWatch {
            watch_id: 0,
            brand: String::from_str(&env, "Not_Found"),
            model: String::from_str(&env, "Not_Found"),
            total_value: 0,
            total_tokens: 0,
            tokens_sold: 0,
            owner: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            is_active: false,
        })
    }

    // Function 4: View token ownership for a specific buyer and watch
    pub fn view_token_balance(env: Env, watch_id: u64, owner: Address) -> u64 {
        let ownership_key = TokenOwnership::Ownership(watch_id, owner);
        env.storage().instance().get(&ownership_key).unwrap_or(0)
    }
}