#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

/* 
 * DATA STRUCTURES
 */

#[contracttype]
#[derive(Clone, Debug)]
pub struct WishlistItem {
    pub id: u64,
    pub name: String,
    pub target_price: u128,
    pub current_price: u128,
    pub is_bought: bool,
}

/* 
 * STORAGE KEYS
 */
const STORAGE_KEY: Symbol = symbol_short!("wishlist");

/* 
 * CONTRACT IMPLEMENTATION
 */

#[contract]
pub struct WishlistTracker;

#[contractimpl]
impl WishlistTracker {

    /// Adds a new item to your manual wishlist.
    /// Returns the unique ID of the added item.
    pub fn add_item(env: Env, name: String, target_price: u128) -> u64 {
        let mut items = Self::get_items(env.clone());
        let id = env.prng().gen::<u64>();

        items.push_back(WishlistItem {
            id,
            name,
            target_price,
            current_price: 0,
            is_bought: false,
        });

        env.storage().instance().set(&STORAGE_KEY, &items);
        id
    }

    /// Manually updates the current market price for a specific item.
    pub fn update_price(env: Env, id: u64, price: u128) -> bool {
        let mut items = Self::get_items(env.clone());
        
        for i in 0..items.len() {
            if let Some(mut item) = items.get(i) {
                if item.id == id {
                    item.current_price = price;
                    items.set(i, item);
                    env.storage().instance().set(&STORAGE_KEY, &items);
                    return true;
                }
            }
        }
        false
    }

    /// Removes an item from the wishlist by its ID.
    pub fn remove_item(env: Env, id: u64) -> bool {
        let mut items = Self::get_items(env.clone());
        
        for i in 0..items.len() {
            if let Some(item) = items.get(i) {
                if item.id == id {
                    items.remove(i);
                    env.storage().instance().set(&STORAGE_KEY, &items);
                    return true;
                }
            }
        }
        false
    }

    /// Fetches all items currently in the wishlist storage.
    pub fn get_items(env: Env) -> Vec<WishlistItem> {
        env.storage().instance().get(&STORAGE_KEY).unwrap_or(Vec::new(&env))
    }

    /// Marks an item as purchased.
    pub fn mark_bought(env: Env, id: u64) -> bool {
        let mut items = Self::get_items(env.clone());
        
        for i in 0..items.len() {
            if let Some(mut item) = items.get(i) {
                if item.id == id {
                    item.is_bought = true;
                    items.set(i, item);
                    env.storage().instance().set(&STORAGE_KEY, &items);
                    return true;
                }
            }
        }
        false
    }
}