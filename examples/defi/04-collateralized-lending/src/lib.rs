#![cfg_attr(target_family = "wasm", no_std)]
#![allow(clippy::too_many_arguments)]
#![allow(deprecated)]

use soroban_sdk::{contract, contractimpl, contracttype, token::TokenClient, Address, Env, Symbol};
use soroban_validation::ttl::{extend_instance, extend_persistent};

#[derive(Clone)]
#[contracttype]
pub struct Position {
    pub collateral: i128,
    pub debt: i128,
}

/// Per-collateral-token risk parameters, denominated in basis points
/// (10_000 bps = 100%). Volatility profiles differ per asset, so each
/// collateral token gets its own LTV and liquidation threshold: stablecoins
/// can safely run ~9_000 bps LTV, blue-chip assets ~7_500, and long-tail
/// assets ~5_000.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CollateralConfig {
    /// Maximum debt-to-collateral ratio for new borrows.
    pub ltv_bps: u32,
    /// Debt-to-collateral ratio above which a position becomes liquidatable.
    pub liquidation_threshold_bps: u32,
}

/// Storage keys.
///
/// Per-user positions are individual persistent entries (`Position(Address)`)
/// so the user set can grow without bound; keeping a single instance-storage
/// `Map<Address, Position>` would grow the instance entry until it hits
/// Soroban's per-entry size limit and make every operation more expensive.
/// Global configuration stays in instance storage and per-token risk profiles
/// in their own persistent entries.
#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    CollateralConfig(Address),
    Position(Address),
}

#[contract]
pub struct LendingContract;

fn token_client<'a>(env: &'a Env, key: &str) -> TokenClient<'a> {
    let token: Address = env
        .storage()
        .instance()
        .get(&Symbol::new(env, key))
        .unwrap();
    TokenClient::new(env, &token)
}

/// The configured collateral token address.
fn collateral_token(env: &Env) -> Address {
    env.storage()
        .instance()
        .get(&Symbol::new(env, "collateral_token"))
        .unwrap()
}

/// Risk parameters for `token`. Falls back to the global `ltv_ratio` /
/// `liquidation_threshold` (percent, as set at initialization) when no
/// per-token config has been stored.
fn read_collateral_config(env: &Env, token: &Address) -> CollateralConfig {
    let key = DataKey::CollateralConfig(token.clone());
    if let Some(config) = env.storage().persistent().get::<_, CollateralConfig>(&key) {
        extend_persistent(env, &key);
        return config;
    }
    let ltv_ratio: i128 = env
        .storage()
        .instance()
        .get(&Symbol::new(env, "ltv_ratio"))
        .unwrap();
    let liquidation_threshold: i128 = env
        .storage()
        .instance()
        .get(&Symbol::new(env, "liquidation_threshold"))
        .unwrap();
    extend_instance(env);
    CollateralConfig {
        ltv_bps: ltv_ratio.checked_mul(100).expect("overflow") as u32,
        liquidation_threshold_bps: liquidation_threshold.checked_mul(100).expect("overflow") as u32,
    }
}

/// Load one user's position from its own persistent entry, refreshing the
/// entry's TTL when it exists. Unknown users get an empty position.
fn load_position(env: &Env, user: &Address) -> Position {
    let key = DataKey::Position(user.clone());
    if let Some(position) = env.storage().persistent().get(&key) {
        extend_persistent(env, &key);
        position
    } else {
        Position {
            collateral: 0,
            debt: 0,
        }
    }
}

/// Write one user's position to its own persistent entry and refresh the
/// entry's TTL so active positions never expire.
fn save_position(env: &Env, user: &Address, position: &Position) {
    let key = DataKey::Position(user.clone());
    env.storage().persistent().set(&key, position);
    extend_persistent(env, &key);
}

/// Delete a user's position entry (used when a position is fully repaid or
/// liquidated away).
fn remove_position(env: &Env, user: &Address) {
    env.storage()
        .persistent()
        .remove(&DataKey::Position(user.clone()));
}

/// Whether emergency mode blocks new collateral and borrows.
fn is_paused(env: &Env) -> bool {
    let paused: bool = env
        .storage()
        .instance()
        .get(&Symbol::new(env, "emergency_paused"))
        .unwrap();
    extend_instance(env);
    paused
}

#[contractimpl]
impl LendingContract {
    pub fn initialize(
        env: Env,
        admin: Address,
        collateral_token: Address,
        loan_token: Address,
        ltv_ratio: i128,
        liquidation_threshold: i128,
        liquidation_incentive: i128,
        partial_liquidation_ratio: i128,
    ) {
        if env
            .storage()
            .instance()
            .has(&Symbol::new(&env, "ltv_ratio"))
        {
            panic!("already initialized");
        }
        // Validate the risk parameters before anything is stored. Ratios are
        // percentages (0..=100): negative values, values above 100, and
        // logically inconsistent combinations would corrupt liquidations.
        if !(0..=100).contains(&ltv_ratio) {
            panic!("invalid ltv_ratio");
        }
        if !(1..=100).contains(&liquidation_threshold) {
            panic!("invalid liquidation_threshold");
        }
        if !(0..=100).contains(&liquidation_incentive) {
            panic!("invalid liquidation_incentive");
        }
        if !(1..=100).contains(&partial_liquidation_ratio) {
            panic!("invalid partial_liquidation_ratio");
        }
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "admin"), &admin);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "collateral_token"), &collateral_token);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "loan_token"), &loan_token);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "ltv_ratio"), &ltv_ratio);
        env.storage().instance().set(
            &Symbol::new(&env, "liquidation_threshold"),
            &liquidation_threshold,
        );
        env.storage().instance().set(
            &Symbol::new(&env, "liquidation_incentive"),
            &liquidation_incentive,
        );
        env.storage().instance().set(
            &Symbol::new(&env, "partial_liquidation_ratio"),
            &partial_liquidation_ratio,
        );
        // Seed the collateral token's risk profile from the global defaults;
        // admins can override it per token via `set_collateral_config`.
        let config = CollateralConfig {
            ltv_bps: ltv_ratio.checked_mul(100).expect("overflow") as u32,
            liquidation_threshold_bps: liquidation_threshold.checked_mul(100).expect("overflow")
                as u32,
        };
        let config_key = DataKey::CollateralConfig(collateral_token.clone());
        env.storage().persistent().set(&config_key, &config);
        extend_persistent(&env, &config_key);
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "emergency_paused"), &false);
        extend_instance(&env);
    }

    pub fn set_emergency_pause(env: Env, admin: Address, paused: bool) {
        let stored_admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "admin"))
            .unwrap();
        extend_instance(&env);
        if admin != stored_admin {
            panic!("not admin");
        }
        admin.require_auth();
        env.storage()
            .instance()
            .set(&Symbol::new(&env, "emergency_paused"), &paused);
        extend_instance(&env);
    }

    /// Admin-only: set the risk profile for one collateral token.
    ///
    /// `ltv_bps` caps new borrowing against that collateral;
    /// `liquidation_threshold_bps` is the debt level above which a position
    /// becomes liquidatable. Both are basis points (10_000 = 100%).
    pub fn set_collateral_config(
        env: Env,
        admin: Address,
        token: Address,
        config: CollateralConfig,
    ) {
        let stored_admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "admin"))
            .unwrap();
        extend_instance(&env);
        if admin != stored_admin {
            panic!("not admin");
        }
        admin.require_auth();
        if config.ltv_bps > 10_000
            || config.liquidation_threshold_bps > 10_000
            || config.ltv_bps > config.liquidation_threshold_bps
        {
            panic!("invalid collateral config");
        }
        let key = DataKey::CollateralConfig(token);
        env.storage().persistent().set(&key, &config);
        extend_persistent(&env, &key);
    }

    /// Read the stored risk profile for a collateral token.
    pub fn get_collateral_config(env: Env, token: Address) -> CollateralConfig {
        read_collateral_config(&env, &token)
    }

    pub fn deposit_collateral(env: Env, user: Address, amount: i128) {
        user.require_auth();
        if is_paused(&env) {
            panic!("emergency paused");
        }
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let mut position = load_position(&env, &user);
        position.collateral += amount;
        save_position(&env, &user, &position);

        token_client(&env, "collateral_token").transfer(
            &user,
            env.current_contract_address(),
            &amount,
        );
    }

    pub fn withdraw_collateral(env: Env, user: Address, amount: i128) {
        user.require_auth();
        if is_paused(&env) {
            panic!("emergency paused");
        }
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let mut position = load_position(&env, &user);
        if position.collateral < amount {
            panic!("insufficient collateral");
        }
        let new_collateral = position.collateral - amount;
        let config = read_collateral_config(&env, &collateral_token(&env));
        let max_borrow = new_collateral
            .checked_mul(config.ltv_bps as i128)
            .expect("overflow")
            / 10_000;
        if max_borrow < position.debt {
            panic!("health factor too low");
        }
        position.collateral = new_collateral;
        save_position(&env, &user, &position);

        token_client(&env, "collateral_token").transfer(
            &env.current_contract_address(),
            &user,
            &amount,
        );
    }

    pub fn borrow(env: Env, user: Address, amount: i128) {
        user.require_auth();
        if is_paused(&env) {
            panic!("emergency paused");
        }
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let mut position = load_position(&env, &user);
        // Per-token LTV instead of one global ratio: stablecoin collateral
        // can be configured near 95%, long-tail assets down to 50%.
        let config = read_collateral_config(&env, &collateral_token(&env));
        let max_borrow = position
            .collateral
            .checked_mul(config.ltv_bps as i128)
            .expect("overflow")
            / 10_000;
        if position.debt + amount > max_borrow {
            panic!("exceeds maximum borrow amount");
        }
        position.debt += amount;
        save_position(&env, &user, &position);

        token_client(&env, "loan_token").transfer(&env.current_contract_address(), &user, &amount);
    }

    pub fn repay(env: Env, user: Address, amount: i128) {
        user.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let mut position = load_position(&env, &user);
        let repay_amount = if amount > position.debt {
            position.debt
        } else {
            amount
        };
        position.debt -= repay_amount;
        save_position(&env, &user, &position);

        if repay_amount > 0 {
            token_client(&env, "loan_token").transfer(
                &user,
                env.current_contract_address(),
                &repay_amount,
            );
        }
    }

    pub fn liquidate(env: Env, liquidator: Address, borrower: Address, repay_amount: i128) {
        liquidator.require_auth();
        let config = read_collateral_config(&env, &collateral_token(&env));
        let liquidation_incentive: i128 = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "liquidation_incentive"))
            .unwrap();
        let partial_liquidation_ratio: i128 = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "partial_liquidation_ratio"))
            .unwrap();
        extend_instance(&env);
        let mut position = load_position(&env, &borrower);
        if position.debt == 0 {
            panic!("no debt to liquidate");
        }
        let collateral_limit = position
            .collateral
            .checked_mul(config.liquidation_threshold_bps as i128)
            .expect("overflow")
            / 10_000;
        if collateral_limit >= position.debt {
            panic!("position is healthy");
        }
        let max_repay = position
            .debt
            .checked_mul(partial_liquidation_ratio)
            .expect("overflow")
            / 100;
        let actual_repay = if repay_amount > max_repay {
            max_repay
        } else {
            repay_amount
        };
        if actual_repay <= 0 {
            panic!("repay amount too small");
        }
        let incentive_factor = 100 + liquidation_incentive;
        let mut collateral_to_seize = actual_repay
            .checked_mul(incentive_factor)
            .expect("overflow")
            / 100;
        let mut final_repay = actual_repay;
        if collateral_to_seize > position.collateral {
            collateral_to_seize = position.collateral;
            final_repay =
                collateral_to_seize.checked_mul(100).expect("overflow") / incentive_factor;
        }
        position.debt -= final_repay;
        position.collateral -= collateral_to_seize;
        let mut liquidator_position = load_position(&env, &liquidator);
        liquidator_position.collateral += collateral_to_seize;
        save_position(&env, &liquidator, &liquidator_position);
        if position.debt == 0 {
            remove_position(&env, &borrower);
        } else {
            save_position(&env, &borrower, &position);
        }

        // The liquidator pays down the debt in loan tokens; the seized
        // collateral stays in the contract, credited to their position.
        token_client(&env, "loan_token").transfer(
            &liquidator,
            env.current_contract_address(),
            &final_repay,
        );
    }

    pub fn emergency_liquidate(env: Env, admin: Address, borrower: Address) {
        admin.require_auth();
        let paused: bool = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "emergency_paused"))
            .unwrap();
        extend_instance(&env);
        if !paused {
            panic!("not in emergency mode");
        }
        let position = load_position(&env, &borrower);
        if position.debt == 0 {
            panic!("no debt to liquidate");
        }
        remove_position(&env, &borrower);
    }

    pub fn get_position(env: Env, user: Address) -> Position {
        load_position(&env, &user)
    }

    pub fn get_health_factor(env: Env, user: Address) -> i128 {
        let config = read_collateral_config(&env, &collateral_token(&env));
        let position = load_position(&env, &user);
        if position.debt == 0 {
            return i128::MAX;
        }
        let numerator = position
            .collateral
            .checked_mul(config.liquidation_threshold_bps as i128)
            .expect("overflow");
        let denominator = position.debt.checked_mul(10_000).expect("overflow");
        numerator / denominator
    }
}

#[cfg(test)]
mod test;
