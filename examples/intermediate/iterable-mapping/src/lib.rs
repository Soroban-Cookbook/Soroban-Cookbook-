#![no_std]
#![allow(clippy::len_without_is_empty)]
//! # Iterable Mapping (canonical)
//!
//! The canonical, minimal iterable map example used by the Soroban Cookbook: a
//! key-value store that keeps a side `Vec<Symbol>` index so keys can be
//! enumerated and paginated (`keys(page)`, `values(page)`) in deterministic
//! insertion order.
//!
//! This crate is the learning entry point and intentionally stays small: it
//! covers only storage, lookup, and paginated iteration.
//!
//! **Relationship to `iterable-mappings`**: the sibling crate
//! `examples/intermediate/iterable-mappings` is an advanced companion that
//! reuses this same side-list pattern and adds collection utilities (filtering,
//! mapping, reducing). Start here, then move to `iterable-mappings` when you
//! need those helpers.

use soroban_sdk::{
    contract, contractimpl, contracttype, vec, Env, IntoVal, Symbol, TryFromVal, Val, Vec,
};

const MAX_PAGE_SIZE: u32 = 100;

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Value(Symbol),
    Keys,
}

#[contract]
pub struct IterableMapping;

#[contractimpl]
impl IterableMapping {
    /// Insert or update a key-value pair. If the key is new, it is appended
    /// to the iteration order.
    pub fn set(env: Env, key: Symbol, value: u32) {
        env.storage()
            .instance()
            .set(&DataKey::Value(key.clone()), &value);
        let mut keys: Vec<Symbol> = read_keys(&env);
        if !keys.iter().any(|existing| existing == key) {
            keys.push_back(key);
            write_keys(&env, &keys);
        }
    }

    /// Get the value for a key.
    pub fn get(env: Env, key: Symbol) -> Option<u32> {
        env.storage().instance().get(&DataKey::Value(key))
    }

    /// Check whether a key exists.
    pub fn contains(env: Env, key: Symbol) -> bool {
        env.storage().instance().has(&DataKey::Value(key))
    }

    /// Remove a key and its value. Returns true if the key was present.
    pub fn remove(env: Env, key: Symbol) -> bool {
        let mut removed = false;
        if env.storage().instance().has(&DataKey::Value(key.clone())) {
            env.storage()
                .instance()
                .remove(&DataKey::Value(key.clone()));
            let keys: Vec<Symbol> = read_keys(&env);
            let mut new_keys = vec![&env];
            for k in keys.iter() {
                if k != key {
                    new_keys.push_back(k);
                } else {
                    removed = true;
                }
            }
            write_keys(&env, &new_keys);
        }
        removed
    }

    /// Return the iteration order of keys, paginated.
    pub fn keys(env: Env, page: u32, page_size: u32) -> Vec<Symbol> {
        let all_keys = read_keys(&env);
        paginate(&env, all_keys, page, page_size)
    }

    /// Return values for all keys, in the same order as `keys`, paginated.
    pub fn values(env: Env, page: u32, page_size: u32) -> Vec<u32> {
        let all_keys = read_keys(&env);
        let mut result = vec![&env];
        for key in paginate(&env, all_keys, page, page_size).iter() {
            let value: u32 = env
                .storage()
                .instance()
                .get(&DataKey::Value(key.clone()))
                .unwrap_or_else(|| panic!("missing value for key"));
            result.push_back(value);
        }
        result
    }

    /// Return key-value pairs, paginated.
    pub fn entries(env: Env, page: u32, page_size: u32) -> Vec<(Symbol, u32)> {
        let all_keys = read_keys(&env);
        let mut result = vec![&env];
        for key in paginate(&env, all_keys, page, page_size).iter() {
            let value: u32 = env
                .storage()
                .instance()
                .get(&DataKey::Value(key.clone()))
                .unwrap_or_else(|| panic!("missing value for key"));
            result.push_back((key, value));
        }
        result
    }

    /// Number of entries in the map.
    pub fn len(env: Env) -> u32 {
        read_keys(&env).len()
    }
}

fn read_keys(env: &Env) -> Vec<Symbol> {
    env.storage()
        .instance()
        .get(&DataKey::Keys)
        .unwrap_or_else(|| vec![env])
}

fn write_keys(env: &Env, keys: &Vec<Symbol>) {
    env.storage().instance().set(&DataKey::Keys, keys);
}

fn paginate<T>(env: &Env, items: Vec<T>, page: u32, page_size: u32) -> Vec<T>
where
    T: Clone + IntoVal<Env, Val> + TryFromVal<Env, Val>,
{
    if page_size == 0 || items.is_empty() {
        return vec![env];
    }
    let page_size = page_size.min(MAX_PAGE_SIZE);
    let start = page.saturating_mul(page_size).min(items.len());
    let end = start.saturating_add(page_size).min(items.len());
    let mut result = vec![env];
    for i in start..end {
        result.push_back(items.get(i).expect("index out of bounds"));
    }
    result
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_set_get_remove() {
        let env = Env::default();
        let contract_id = env.register_contract(None, IterableMapping);
        let client = IterableMappingClient::new(&env, &contract_id);

        client.set(&Symbol::new(&env, "a"), &1);
        client.set(&Symbol::new(&env, "b"), &2);
        assert_eq!(client.get(&Symbol::new(&env, "a")), Some(1));
        assert_eq!(client.len(), 2);
        assert!(client.contains(&Symbol::new(&env, "a")));

        assert!(client.remove(&Symbol::new(&env, "a")));
        assert!(!client.contains(&Symbol::new(&env, "a")));
        assert_eq!(client.len(), 1);
        assert!(!client.remove(&Symbol::new(&env, "a")));
    }

    #[test]
    fn test_pagination() {
        let env = Env::default();
        let contract_id = env.register_contract(None, IterableMapping);
        let client = IterableMappingClient::new(&env, &contract_id);

        for (key, value) in [
            ("key0", 0),
            ("key1", 1),
            ("key2", 2),
            ("key3", 3),
            ("key4", 4),
        ] {
            client.set(&Symbol::new(&env, key), &value);
        }

        let page1 = client.keys(&0, &2);
        assert_eq!(page1.len(), 2);
        assert_eq!(page1.get(0).unwrap(), Symbol::new(&env, "key0"));
        assert_eq!(page1.get(1).unwrap(), Symbol::new(&env, "key1"));

        let page2 = client.keys(&1, &2);
        assert_eq!(page2.len(), 2);
        assert_eq!(page2.get(0).unwrap(), Symbol::new(&env, "key2"));

        let page3 = client.keys(&2, &2);
        assert_eq!(page3.len(), 1);
        assert_eq!(page3.get(0).unwrap(), Symbol::new(&env, "key4"));

        let values = client.values(&0, &2);
        assert_eq!(values.len(), 2);
        assert_eq!(values.get(0).unwrap(), 0);
        assert_eq!(values.get(1).unwrap(), 1);
    }
}
