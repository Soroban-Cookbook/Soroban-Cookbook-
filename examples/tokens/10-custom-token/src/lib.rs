#![cfg_attr(target_family = "wasm", no_std)]
#![allow(deprecated)]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, Env, String,
    Symbol, Vec,
};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    TotalSupply,
    Name,
    Symbol,
    Decimals,
    Balance(Address),
    Allowance(Address, Address),
    MultiSigThreshold,
    MultiSigSigners,
    Paused,
}

#[contracttype]
#[derive(Clone)]
pub struct TransferEventData {
    pub amount: i128,
}

#[contracttype]
#[derive(Clone)]
pub struct ApprovalEventData {
    pub amount: i128,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum TokenError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    InsufficientBalance = 4,
    InvalidAmount = 5,
    ArithmeticOverflow = 6,
    AllowanceExceeded = 7,
    Paused = 8,
    InvalidThreshold = 9,
    NotSigner = 10,
    InsufficientApprovals = 11,
}

const EVENT_NAMESPACE: Symbol = symbol_short!("events");
const EVENT_TRANSFER: Symbol = symbol_short!("transfer");
const EVENT_APPROVE: Symbol = symbol_short!("approve");
const EVENT_MULTI_SIG: Symbol = symbol_short!("multi_sig");

/// Token setup passed to `initialize`. The admin is passed separately because
/// it also receives the initial supply.
#[derive(Clone)]
#[contracttype]
pub struct TokenConfig {
    pub name: String,
    pub symbol: Symbol,
    pub decimals: u32,
    pub initial_supply: i128,
    pub threshold: u32,
    pub signers: Vec<Address>,
}

#[contract]
pub struct CustomToken;

#[contractimpl]
impl CustomToken {
    pub fn initialize(env: Env, admin: Address, config: TokenConfig) -> Result<(), TokenError> {
        let TokenConfig {
            name,
            symbol,
            decimals,
            initial_supply,
            threshold,
            signers,
        } = config;
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(TokenError::AlreadyInitialized);
        }
        if initial_supply < 0 {
            return Err(TokenError::InvalidAmount);
        }
        if threshold == 0 || threshold > signers.len() {
            return Err(TokenError::InvalidThreshold);
        }

        admin.require_auth();

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Name, &name);
        env.storage().instance().set(&DataKey::Symbol, &symbol);
        env.storage().instance().set(&DataKey::Decimals, &decimals);
        env.storage()
            .instance()
            .set(&DataKey::TotalSupply, &initial_supply);
        env.storage()
            .instance()
            .set(&DataKey::MultiSigThreshold, &threshold);
        env.storage()
            .instance()
            .set(&DataKey::MultiSigSigners, &signers);
        env.storage().instance().set(&DataKey::Paused, &false);
        env.storage()
            .persistent()
            .set(&DataKey::Balance(admin.clone()), &initial_supply);

        Ok(())
    }

    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) -> Result<(), TokenError> {
        from.require_auth();
        ensure_not_paused(&env)?;
        ensure_initialized(&env)?;
        require_positive(amount)?;

        let from_balance = read_balance(&env, &from);
        if from_balance < amount {
            return Err(TokenError::InsufficientBalance);
        }

        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &(from_balance - amount));

        let to_balance = read_balance(&env, &to);
        let new_to_balance = to_balance
            .checked_add(amount)
            .ok_or(TokenError::ArithmeticOverflow)?;
        env.storage()
            .persistent()
            .set(&DataKey::Balance(to.clone()), &new_to_balance);

        publish_transfer(&env, from, to, amount);
        Ok(())
    }

    pub fn approve(
        env: Env,
        owner: Address,
        spender: Address,
        amount: i128,
    ) -> Result<(), TokenError> {
        owner.require_auth();
        ensure_not_paused(&env)?;
        ensure_initialized(&env)?;
        if amount < 0 {
            return Err(TokenError::InvalidAmount);
        }

        env.storage()
            .persistent()
            .set(&DataKey::Allowance(owner.clone(), spender.clone()), &amount);

        publish_approval(&env, owner, spender, amount);
        Ok(())
    }

    pub fn transfer_from(
        env: Env,
        spender: Address,
        owner: Address,
        to: Address,
        amount: i128,
    ) -> Result<(), TokenError> {
        spender.require_auth();
        ensure_not_paused(&env)?;
        require_positive(amount)?;
        ensure_initialized(&env)?;

        let allowance = read_allowance(&env, &owner, &spender);
        if allowance < amount {
            return Err(TokenError::AllowanceExceeded);
        }

        let owner_balance = read_balance(&env, &owner);
        if owner_balance < amount {
            return Err(TokenError::InsufficientBalance);
        }

        env.storage().persistent().set(
            &DataKey::Allowance(owner.clone(), spender.clone()),
            &(allowance - amount),
        );
        env.storage()
            .persistent()
            .set(&DataKey::Balance(owner.clone()), &(owner_balance - amount));

        let to_balance = read_balance(&env, &to);
        let new_to_balance = to_balance
            .checked_add(amount)
            .ok_or(TokenError::ArithmeticOverflow)?;
        env.storage()
            .persistent()
            .set(&DataKey::Balance(to.clone()), &new_to_balance);

        publish_transfer(&env, owner, to, amount);
        Ok(())
    }

    pub fn balance(env: Env, user: Address) -> i128 {
        read_balance(&env, &user)
    }

    pub fn allowance(env: Env, owner: Address, spender: Address) -> i128 {
        read_allowance(&env, &owner, &spender)
    }

    pub fn total_supply(env: Env) -> Result<i128, TokenError> {
        ensure_initialized(&env)?;
        Ok(read_total_supply(&env))
    }

    pub fn name(env: Env) -> Result<String, TokenError> {
        read_name(&env)
    }

    pub fn symbol(env: Env) -> Result<Symbol, TokenError> {
        read_symbol(&env)
    }

    pub fn decimals(env: Env) -> Result<u32, TokenError> {
        read_decimals(&env)
    }

    pub fn admin(env: Env) -> Result<Address, TokenError> {
        read_admin(&env)
    }

    pub fn mint(env: Env, admin: Address, to: Address, amount: i128) -> Result<i128, TokenError> {
        admin.require_auth();
        ensure_not_paused(&env)?;
        if admin != read_admin(&env)? {
            return Err(TokenError::Unauthorized);
        }
        require_positive(amount)?;

        let to_balance = read_balance(&env, &to);
        let new_to_balance = to_balance
            .checked_add(amount)
            .ok_or(TokenError::ArithmeticOverflow)?;
        let total_supply = read_total_supply(&env);
        let new_supply = total_supply
            .checked_add(amount)
            .ok_or(TokenError::ArithmeticOverflow)?;

        env.storage()
            .persistent()
            .set(&DataKey::Balance(to.clone()), &new_to_balance);
        env.storage()
            .instance()
            .set(&DataKey::TotalSupply, &new_supply);

        publish_transfer(&env, env.current_contract_address(), to, amount);
        Ok(new_to_balance)
    }

    pub fn burn(env: Env, owner: Address, amount: i128) -> Result<i128, TokenError> {
        owner.require_auth();
        ensure_not_paused(&env)?;
        require_positive(amount)?;
        ensure_initialized(&env)?;

        let owner_balance = read_balance(&env, &owner);
        if owner_balance < amount {
            return Err(TokenError::InsufficientBalance);
        }

        let total_supply = read_total_supply(&env);
        let new_owner_balance = owner_balance - amount;
        let new_supply = total_supply - amount;

        env.storage()
            .persistent()
            .set(&DataKey::Balance(owner.clone()), &new_owner_balance);
        env.storage()
            .instance()
            .set(&DataKey::TotalSupply, &new_supply);

        publish_transfer(&env, owner, env.current_contract_address(), amount);
        Ok(new_owner_balance)
    }

    pub fn set_pause(env: Env, admin: Address, paused: bool) -> Result<(), TokenError> {
        admin.require_auth();
        if admin != read_admin(&env)? {
            return Err(TokenError::Unauthorized);
        }
        env.storage().instance().set(&DataKey::Paused, &paused);
        Ok(())
    }

    pub fn is_paused(env: Env) -> bool {
        env.storage()
            .instance()
            .get(&DataKey::Paused)
            .unwrap_or(false)
    }

    pub fn update_signers(
        env: Env,
        admin: Address,
        threshold: u32,
        signers: Vec<Address>,
    ) -> Result<(), TokenError> {
        admin.require_auth();
        if admin != read_admin(&env)? {
            return Err(TokenError::Unauthorized);
        }
        if threshold == 0 || threshold > signers.len() {
            return Err(TokenError::InvalidThreshold);
        }

        env.storage()
            .instance()
            .set(&DataKey::MultiSigThreshold, &threshold);
        env.storage()
            .instance()
            .set(&DataKey::MultiSigSigners, &signers);
        Ok(())
    }

    pub fn get_signers(env: Env) -> Result<(u32, Vec<Address>), TokenError> {
        ensure_initialized(&env)?;
        let threshold: u32 = env
            .storage()
            .instance()
            .get(&DataKey::MultiSigThreshold)
            .unwrap_or(0);
        let signers: Vec<Address> = env
            .storage()
            .instance()
            .get(&DataKey::MultiSigSigners)
            .unwrap_or(Vec::new(&env));
        Ok((threshold, signers))
    }

    pub fn multi_sig_transfer(
        env: Env,
        signers: Vec<Address>,
        to: Address,
        amount: i128,
    ) -> Result<(), TokenError> {
        ensure_not_paused(&env)?;
        ensure_initialized(&env)?;
        require_positive(amount)?;

        let (threshold, authorized): (u32, Vec<Address>) = Self::get_signers(env.clone())?;

        if signers.len() != threshold {
            return Err(TokenError::InsufficientApprovals);
        }

        let mut seen: Vec<Address> = Vec::new(&env);
        for signer in signers.iter() {
            if seen.contains(&signer) {
                return Err(TokenError::InsufficientApprovals);
            }
            seen.push_back(signer.clone());
            if !authorized.contains(&signer) {
                return Err(TokenError::NotSigner);
            }
            signer.require_auth();
        }

        let from = env.current_contract_address();
        let from_balance = read_balance(&env, &from);
        if from_balance < amount {
            return Err(TokenError::InsufficientBalance);
        }

        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &(from_balance - amount));

        let to_balance = read_balance(&env, &to);
        let new_to_balance = to_balance
            .checked_add(amount)
            .ok_or(TokenError::ArithmeticOverflow)?;
        env.storage()
            .persistent()
            .set(&DataKey::Balance(to.clone()), &new_to_balance);

        publish_multi_sig_transfer(&env, signers, to.clone(), amount);
        publish_transfer(&env, from, to, amount);
        Ok(())
    }
}

fn publish_transfer(env: &Env, from: Address, to: Address, amount: i128) {
    env.events().publish(
        (EVENT_NAMESPACE, EVENT_TRANSFER, from, to),
        TransferEventData { amount },
    );
}

fn publish_approval(env: &Env, owner: Address, spender: Address, amount: i128) {
    env.events().publish(
        (EVENT_NAMESPACE, EVENT_APPROVE, owner, spender),
        ApprovalEventData { amount },
    );
}

fn publish_multi_sig_transfer(env: &Env, signers: Vec<Address>, to: Address, amount: i128) {
    env.events().publish(
        (EVENT_NAMESPACE, EVENT_MULTI_SIG, signers, to),
        TransferEventData { amount },
    );
}

fn require_positive(amount: i128) -> Result<(), TokenError> {
    if amount <= 0 {
        return Err(TokenError::InvalidAmount);
    }
    Ok(())
}

fn ensure_initialized(env: &Env) -> Result<(), TokenError> {
    if env.storage().instance().has(&DataKey::Admin) {
        Ok(())
    } else {
        Err(TokenError::NotInitialized)
    }
}

fn ensure_not_paused(env: &Env) -> Result<(), TokenError> {
    if env
        .storage()
        .instance()
        .get(&DataKey::Paused)
        .unwrap_or(false)
    {
        Err(TokenError::Paused)
    } else {
        Ok(())
    }
}

fn read_admin(env: &Env) -> Result<Address, TokenError> {
    env.storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(TokenError::NotInitialized)
}

fn read_name(env: &Env) -> Result<String, TokenError> {
    env.storage()
        .instance()
        .get(&DataKey::Name)
        .ok_or(TokenError::NotInitialized)
}

fn read_symbol(env: &Env) -> Result<Symbol, TokenError> {
    env.storage()
        .instance()
        .get(&DataKey::Symbol)
        .ok_or(TokenError::NotInitialized)
}

fn read_decimals(env: &Env) -> Result<u32, TokenError> {
    env.storage()
        .instance()
        .get(&DataKey::Decimals)
        .ok_or(TokenError::NotInitialized)
}

fn read_total_supply(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&DataKey::TotalSupply)
        .unwrap_or(0)
}

fn read_balance(env: &Env, user: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::Balance(user.clone()))
        .unwrap_or(0)
}

fn read_allowance(env: &Env, owner: &Address, spender: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::Allowance(owner.clone(), spender.clone()))
        .unwrap_or(0)
}

#[cfg(test)]
mod test;
