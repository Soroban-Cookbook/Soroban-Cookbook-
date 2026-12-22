#![cfg_attr(target_family = "wasm", no_std)]
#![allow(deprecated)]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, token::TokenClient, Address, Env,
};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    TokenX,
    TokenY,
    TotalSupply,
    LpBalance(Address),
    Entered,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum AmmError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    InvalidAmount = 3,
    InsufficientLiquidity = 4,
    InsufficientLpBalance = 5,
    InsufficientOutputAmount = 6,
    RatioMismatch = 7,
    InvalidTokenPair = 8,
    ArithmeticOverflow = 9,
    Reentrancy = 10,
}

/// LP shares locked forever by the very first deposit.
///
/// The first deposit mints `sqrt(amount_x * amount_y)` shares, but only
/// `sqrt(..) - MINIMUM_LIQUIDITY` go to the provider. The rest are counted in
/// the total supply and credited to nobody, so they can never be redeemed.
///
/// Without this lock a first provider could deposit 1 unit of each token, hold
/// 100% of a 1-share supply, then donate tokens straight to the contract to
/// inflate the value of a share. Later deposits would round down to almost
/// nothing and the donor would collect the difference. With the lock the supply
/// can never fall below `MINIMUM_LIQUIDITY`, so a donation mostly benefits the
/// locked shares and the attacker cannot recover it.
pub const MINIMUM_LIQUIDITY: i128 = 1000;

const FEE_NUMERATOR: i128 = 997;
const FEE_DENOMINATOR: i128 = 1000;

// Keep the lock alive across authorization, reserve reads, and every transfer.
// Drop releases it on normal returns (including Err); host rollback handles traps.
//
// One lock is shared by every reserve-changing entry point (`add_liquidity`,
// `remove_liquidity`, and `swap`), so a hookable token cannot re-enter the AMM
// while any of them is between its checks and its external calls.
//
// The lock lives in temporary storage rather than instance storage: it is only
// meaningful for the duration of a single call tree, never needs to survive the
// transaction, and temporary entries are cheaper to write than instance entries
// (no ledger-state commitment), so the guard does not add persistent I/O to
// every swap.
struct AmmGuard(Env);

impl AmmGuard {
    fn enter(env: &Env) -> Result<Self, AmmError> {
        if env
            .storage()
            .temporary()
            .get(&DataKey::Entered)
            .unwrap_or(false)
        {
            return Err(AmmError::Reentrancy);
        }
        env.storage().temporary().set(&DataKey::Entered, &true);
        Ok(Self(env.clone()))
    }
}

impl Drop for AmmGuard {
    fn drop(&mut self) {
        self.0.storage().temporary().remove(&DataKey::Entered);
    }
}

#[contract]
pub struct ConstantProductAmm;

#[contractimpl]
impl ConstantProductAmm {
    pub fn initialize(env: Env, token_x: Address, token_y: Address) -> Result<(), AmmError> {
        if env.storage().instance().has(&DataKey::TokenX)
            || env.storage().instance().has(&DataKey::TokenY)
        {
            return Err(AmmError::AlreadyInitialized);
        }
        if token_x == token_y {
            return Err(AmmError::InvalidTokenPair);
        }

        env.storage().instance().set(&DataKey::TokenX, &token_x);
        env.storage().instance().set(&DataKey::TokenY, &token_y);
        env.storage().instance().set(&DataKey::TotalSupply, &0i128);

        Ok(())
    }

    /// Deposit `amount_x` and `amount_y` and receive LP shares in return.
    ///
    /// The very first deposit sets the price. It mints `sqrt(x * y)` shares in
    /// total, of which `MINIMUM_LIQUIDITY` are locked (counted in the supply but
    /// held by no one) and the rest, `sqrt(x * y) - MINIMUM_LIQUIDITY`, go to the
    /// provider, which is also the return value. A first deposit whose
    /// `sqrt(x * y)` does not exceed `MINIMUM_LIQUIDITY` is rejected with
    /// `InvalidAmount`.
    pub fn add_liquidity(
        env: Env,
        provider: Address,
        amount_x: i128,
        amount_y: i128,
    ) -> Result<i128, AmmError> {
        // Acquire the shared lock before authorization and before any token
        // call, so a hookable token cannot re-enter the AMM while the deposit
        // is being priced.
        let _guard = AmmGuard::enter(&env)?;
        require_positive(amount_x)?;
        require_positive(amount_y)?;
        provider.require_auth();

        let token_x = read_token(&env, DataKey::TokenX)?;
        let token_y = read_token(&env, DataKey::TokenY)?;
        let contract = env.current_contract_address();
        let reserve_x = TokenClient::new(&env, &token_x).balance(&contract);
        let reserve_y = TokenClient::new(&env, &token_y).balance(&contract);
        let total_supply = read_total_supply(&env);
        let is_first_deposit = total_supply == 0;

        // Checks: the ratio, share, and overflow checks all run before any
        // state changes, so a rejected deposit never mints LP shares.
        let minted = if is_first_deposit {
            let liquidity = integer_sqrt(
                amount_x
                    .checked_mul(amount_y)
                    .ok_or(AmmError::ArithmeticOverflow)?,
            );
            // The provider must be left with a positive share once
            // MINIMUM_LIQUIDITY is set aside.
            if liquidity <= MINIMUM_LIQUIDITY {
                return Err(AmmError::InvalidAmount);
            }
            liquidity - MINIMUM_LIQUIDITY
        } else {
            if reserve_x == 0 || reserve_y == 0 {
                return Err(AmmError::InsufficientLiquidity);
            }
            if amount_x
                .checked_mul(reserve_y)
                .ok_or(AmmError::ArithmeticOverflow)?
                != amount_y
                    .checked_mul(reserve_x)
                    .ok_or(AmmError::ArithmeticOverflow)?
            {
                return Err(AmmError::RatioMismatch);
            }
            let share_x = amount_x
                .checked_mul(total_supply)
                .ok_or(AmmError::ArithmeticOverflow)?
                .checked_div(reserve_x)
                .ok_or(AmmError::ArithmeticOverflow)?;
            let share_y = amount_y
                .checked_mul(total_supply)
                .ok_or(AmmError::ArithmeticOverflow)?
                .checked_div(reserve_y)
                .ok_or(AmmError::ArithmeticOverflow)?;
            let minted = if share_x < share_y { share_x } else { share_y };
            if minted <= 0 {
                return Err(AmmError::InvalidAmount);
            }
            minted
        };

        // Effects: the LP accounting is finalized before the external calls, so
        // reserves and LP supply can never be observed half-updated.
        mint_lp(&env, &provider, minted)?;
        if is_first_deposit {
            lock_lp(&env, MINIMUM_LIQUIDITY)?;
        }

        // Interactions: the token transfers happen last. If either transfer
        // fails, Soroban rolls the whole invocation back, including the mint.
        TokenClient::new(&env, &token_x).transfer(&provider, &contract, &amount_x);
        TokenClient::new(&env, &token_y).transfer(&provider, &contract, &amount_y);

        Ok(minted)
    }

    pub fn remove_liquidity(
        env: Env,
        provider: Address,
        lp_amount: i128,
    ) -> Result<(i128, i128), AmmError> {
        // Same shared lock as `add_liquidity` and `swap`: the burn below is an
        // effect that must not be interleaved with a re-entrant transfer.
        let _guard = AmmGuard::enter(&env)?;
        require_positive(lp_amount)?;
        provider.require_auth();

        let token_x = read_token(&env, DataKey::TokenX)?;
        let token_y = read_token(&env, DataKey::TokenY)?;
        let contract = env.current_contract_address();
        let reserve_x = TokenClient::new(&env, &token_x).balance(&contract);
        let reserve_y = TokenClient::new(&env, &token_y).balance(&contract);
        let total_supply = read_total_supply(&env);

        if total_supply == 0 || lp_amount > total_supply {
            return Err(AmmError::InsufficientLpBalance);
        }

        let amount_x = reserve_x
            .checked_mul(lp_amount)
            .ok_or(AmmError::ArithmeticOverflow)?
            .checked_div(total_supply)
            .ok_or(AmmError::ArithmeticOverflow)?;
        let amount_y = reserve_y
            .checked_mul(lp_amount)
            .ok_or(AmmError::ArithmeticOverflow)?
            .checked_div(total_supply)
            .ok_or(AmmError::ArithmeticOverflow)?;

        if amount_x <= 0 || amount_y <= 0 {
            return Err(AmmError::InsufficientLiquidity);
        }

        // Effects: the burn happens before the external calls.
        burn_lp(&env, &provider, lp_amount)?;
        // Interactions: the payout transfers happen last.
        TokenClient::new(&env, &token_x).transfer(&contract, &provider, &amount_x);
        TokenClient::new(&env, &token_y).transfer(&contract, &provider, &amount_y);

        Ok((amount_x, amount_y))
    }

    pub fn swap(
        env: Env,
        trader: Address,
        sell_token: Address,
        sell_amount: i128,
        min_buy_amount: i128,
    ) -> Result<i128, AmmError> {
        let _guard = AmmGuard::enter(&env)?;
        require_positive(sell_amount)?;
        if min_buy_amount < 0 {
            return Err(AmmError::InvalidAmount);
        }
        trader.require_auth();

        let token_x = read_token(&env, DataKey::TokenX)?;
        let token_y = read_token(&env, DataKey::TokenY)?;
        let contract = env.current_contract_address();
        let reserve_x = TokenClient::new(&env, &token_x).balance(&contract);
        let reserve_y = TokenClient::new(&env, &token_y).balance(&contract);

        if reserve_x == 0 || reserve_y == 0 {
            return Err(AmmError::InsufficientLiquidity);
        }

        let (buy_token, reserve_in, reserve_out) = if sell_token == token_x {
            (token_y.clone(), reserve_x, reserve_y)
        } else if sell_token == token_y {
            (token_x.clone(), reserve_y, reserve_x)
        } else {
            return Err(AmmError::InvalidTokenPair);
        };

        let amount_in_with_fee = apply_fee(sell_amount)?;
        let amount_out = compute_amount_out(amount_in_with_fee, reserve_in, reserve_out)?;
        if amount_out < min_buy_amount {
            return Err(AmmError::InsufficientOutputAmount);
        }

        TokenClient::new(&env, &sell_token).transfer(&trader, &contract, &sell_amount);
        TokenClient::new(&env, &buy_token).transfer(&contract, &trader, &amount_out);

        Ok(amount_out)
    }

    pub fn lp_balance(env: Env, provider: Address) -> i128 {
        read_lp_balance(&env, &provider)
    }

    pub fn total_supply(env: Env) -> i128 {
        read_total_supply(&env)
    }

    pub fn reserves(env: Env) -> Result<(i128, i128), AmmError> {
        let token_x = read_token(&env, DataKey::TokenX)?;
        let token_y = read_token(&env, DataKey::TokenY)?;
        let contract = env.current_contract_address();
        let reserve_x = TokenClient::new(&env, &token_x).balance(&contract);
        let reserve_y = TokenClient::new(&env, &token_y).balance(&contract);
        Ok((reserve_x, reserve_y))
    }
}

fn read_token(env: &Env, key: DataKey) -> Result<Address, AmmError> {
    env.storage()
        .instance()
        .get(&key)
        .ok_or(AmmError::NotInitialized)
}

fn read_total_supply(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&DataKey::TotalSupply)
        .unwrap_or(0)
}

fn read_lp_balance(env: &Env, provider: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::LpBalance(provider.clone()))
        .unwrap_or(0)
}

fn set_lp_balance(env: &Env, provider: &Address, amount: i128) {
    env.storage()
        .persistent()
        .set(&DataKey::LpBalance(provider.clone()), &amount);
}

fn mint_lp(env: &Env, provider: &Address, amount: i128) -> Result<(), AmmError> {
    let current_balance = read_lp_balance(env, provider);
    let new_balance = current_balance
        .checked_add(amount)
        .ok_or(AmmError::ArithmeticOverflow)?;
    let total_supply = read_total_supply(env);
    let new_supply = total_supply
        .checked_add(amount)
        .ok_or(AmmError::ArithmeticOverflow)?;
    set_lp_balance(env, provider, new_balance);
    env.storage()
        .instance()
        .set(&DataKey::TotalSupply, &new_supply);
    Ok(())
}

/// Add `amount` shares to the total supply without crediting any account. No
/// balance holds them, so `burn_lp` can never remove them again.
fn lock_lp(env: &Env, amount: i128) -> Result<(), AmmError> {
    let new_supply = read_total_supply(env)
        .checked_add(amount)
        .ok_or(AmmError::ArithmeticOverflow)?;
    env.storage()
        .instance()
        .set(&DataKey::TotalSupply, &new_supply);
    Ok(())
}

fn burn_lp(env: &Env, provider: &Address, amount: i128) -> Result<(), AmmError> {
    let current_balance = read_lp_balance(env, provider);
    if current_balance < amount {
        return Err(AmmError::InsufficientLpBalance);
    }
    let total_supply = read_total_supply(env);
    let new_balance = current_balance - amount;
    let new_supply = total_supply - amount;
    set_lp_balance(env, provider, new_balance);
    env.storage()
        .instance()
        .set(&DataKey::TotalSupply, &new_supply);
    Ok(())
}

fn require_positive(amount: i128) -> Result<(), AmmError> {
    if amount <= 0 {
        return Err(AmmError::InvalidAmount);
    }
    Ok(())
}

fn apply_fee(amount: i128) -> Result<i128, AmmError> {
    let adjusted = amount
        .checked_mul(FEE_NUMERATOR)
        .ok_or(AmmError::ArithmeticOverflow)?
        .checked_div(FEE_DENOMINATOR)
        .ok_or(AmmError::ArithmeticOverflow)?;
    if adjusted <= 0 {
        return Err(AmmError::InvalidAmount);
    }
    Ok(adjusted)
}

fn compute_amount_out(
    amount_in: i128,
    reserve_in: i128,
    reserve_out: i128,
) -> Result<i128, AmmError> {
    if amount_in <= 0 {
        return Err(AmmError::InvalidAmount);
    }
    let numerator = amount_in
        .checked_mul(reserve_out)
        .ok_or(AmmError::ArithmeticOverflow)?;
    let denominator = reserve_in
        .checked_add(amount_in)
        .ok_or(AmmError::ArithmeticOverflow)?;
    let amount_out = numerator
        .checked_div(denominator)
        .ok_or(AmmError::ArithmeticOverflow)?;
    if amount_out <= 0 {
        return Err(AmmError::InsufficientOutputAmount);
    }
    Ok(amount_out)
}

fn integer_sqrt(value: i128) -> i128 {
    if value <= 0 {
        return 0;
    }
    let n = value as u128;
    let mut x = n;
    let mut y = (x + 1) >> 1;
    while y < x {
        x = y;
        y = (x + n / x) >> 1;
    }
    x as i128
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{
        contract, contracterror, contractimpl, contracttype, testutils::Address as _, Address, Env,
    };

    #[contracttype]
    #[derive(Clone)]
    pub enum TokenDataKey {
        Initialized,
        Balance(Address),
        Hook,
        HookStage,
        RejectedCallbacks,
        FailTransfers,
        ObserveAmm,
        ObservedLpBalance,
    }

    #[contracterror]
    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    #[repr(u32)]
    pub enum TokenError {
        AlreadyInitialized = 1,
        InvalidAmount = 2,
        InsufficientBalance = 3,
    }

    #[contract]
    pub struct TestToken;

    #[contractimpl]
    impl TestToken {
        pub fn set_hook(env: Env, amm: Address, trader: Address, sell_token: Address, stage: u32) {
            env.storage()
                .instance()
                .set(&TokenDataKey::Hook, &(amm, trader, sell_token));
            env.storage()
                .instance()
                .set(&TokenDataKey::HookStage, &stage);
        }

        pub fn rejected_callbacks(env: Env) -> u32 {
            env.storage()
                .instance()
                .get(&TokenDataKey::RejectedCallbacks)
                .unwrap_or(0)
        }

        pub fn fail_transfers(env: Env, fail: bool) {
            env.storage()
                .instance()
                .set(&TokenDataKey::FailTransfers, &fail);
        }

        /// Record the AMM's LP balance from inside the next `transfer`, so a
        /// test can observe the AMM state at the moment of the external call.
        pub fn observe_amm(env: Env, amm: Address) {
            env.storage()
                .instance()
                .set(&TokenDataKey::ObserveAmm, &amm);
        }

        pub fn observed_lp_balance(env: Env) -> i128 {
            env.storage()
                .instance()
                .get(&TokenDataKey::ObservedLpBalance)
                .unwrap_or(0)
        }

        pub fn initialize(env: Env, owner: Address, balance: i128) -> Result<(), TokenError> {
            if env.storage().instance().has(&TokenDataKey::Initialized) {
                return Err(TokenError::AlreadyInitialized);
            }
            if balance < 0 {
                return Err(TokenError::InvalidAmount);
            }
            env.storage()
                .instance()
                .set(&TokenDataKey::Initialized, &true);
            env.storage()
                .persistent()
                .set(&TokenDataKey::Balance(owner), &balance);
            Ok(())
        }

        pub fn mint(env: Env, to: Address, amount: i128) -> Result<(), TokenError> {
            if amount <= 0 {
                return Err(TokenError::InvalidAmount);
            }
            let current = env
                .storage()
                .persistent()
                .get(&TokenDataKey::Balance(to.clone()))
                .unwrap_or(0i128);
            let next = current
                .checked_add(amount)
                .ok_or(TokenError::InvalidAmount)?;
            env.storage()
                .persistent()
                .set(&TokenDataKey::Balance(to), &next);
            Ok(())
        }

        pub fn transfer(
            env: Env,
            from: Address,
            to: Address,
            amount: i128,
        ) -> Result<(), TokenError> {
            attempt_callback(&env, 2);
            observe_amm_state(&env, &from);
            if env
                .storage()
                .instance()
                .get(&TokenDataKey::FailTransfers)
                .unwrap_or(false)
            {
                return Err(TokenError::InsufficientBalance);
            }
            if amount <= 0 {
                return Err(TokenError::InvalidAmount);
            }
            from.require_auth();
            let current = env
                .storage()
                .persistent()
                .get(&TokenDataKey::Balance(from.clone()))
                .unwrap_or(0i128);
            if current < amount {
                return Err(TokenError::InsufficientBalance);
            }
            let next_from = current - amount;
            let next_to = env
                .storage()
                .persistent()
                .get(&TokenDataKey::Balance(to.clone()))
                .unwrap_or(0i128)
                .checked_add(amount)
                .ok_or(TokenError::InvalidAmount)?;
            env.storage()
                .persistent()
                .set(&TokenDataKey::Balance(from), &next_from);
            env.storage()
                .persistent()
                .set(&TokenDataKey::Balance(to), &next_to);
            Ok(())
        }

        pub fn balance(env: Env, who: Address) -> i128 {
            attempt_callback(&env, 1);
            env.storage()
                .persistent()
                .get(&TokenDataKey::Balance(who))
                .unwrap_or(0i128)
        }
    }

    fn attempt_callback(env: &Env, stage: u32) {
        if env
            .storage()
            .instance()
            .get::<_, u32>(&TokenDataKey::HookStage)
            != Some(stage)
        {
            return;
        }
        let (amm, trader, sell_token): (Address, Address, Address) =
            env.storage().instance().get(&TokenDataKey::Hook).unwrap();
        // The host rejects a callback before the AMM body is reached. Test the
        // application mutex separately below rather than attributing this to it.
        assert_eq!(
            ConstantProductAmmClient::new(env, &amm).try_swap(&trader, &sell_token, &100, &0),
            Err(Err(soroban_sdk::InvokeError::Abort))
        );
        assert_eq!(
            ConstantProductAmmClient::new(env, &amm).try_add_liquidity(&trader, &100, &100),
            Err(Err(soroban_sdk::InvokeError::Abort))
        );
        let count: u32 = env
            .storage()
            .instance()
            .get(&TokenDataKey::RejectedCallbacks)
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&TokenDataKey::RejectedCallbacks, &(count + 1));
    }

    /// Read the AMM's LP balance while the token transfer is still running, so
    /// a test can tell whether the AMM finalized its LP accounting before the
    /// external call. Persistent entries are read straight from the ledger map,
    /// so this sees the value the AMM has written so far.
    fn observe_amm_state(env: &Env, provider: &Address) {
        let amm: Option<Address> = env.storage().instance().get(&TokenDataKey::ObserveAmm);
        let Some(amm) = amm else {
            return;
        };
        let lp_balance: i128 = env.as_contract(&amm, || {
            env.storage()
                .persistent()
                .get(&DataKey::LpBalance(provider.clone()))
                .unwrap_or(0)
        });
        env.storage()
            .instance()
            .set(&TokenDataKey::ObservedLpBalance, &lp_balance);
    }

    struct Fixture {
        env: Env,
        token_x: TestTokenClient<'static>,
        token_y: TestTokenClient<'static>,
        amm: ConstantProductAmmClient<'static>,
        alice: Address,
        bob: Address,
    }

    fn setup() -> Fixture {
        let env = Env::default();
        env.mock_all_auths();

        let alice = Address::generate(&env);
        let bob = Address::generate(&env);

        let token_x_id = env.register(TestToken, ());
        let token_y_id = env.register(TestToken, ());
        let token_x = TestTokenClient::new(&env, &token_x_id);
        let token_y = TestTokenClient::new(&env, &token_y_id);

        token_x.initialize(&alice, &10_000);
        token_x.mint(&bob, &5_000);
        token_y.initialize(&alice, &10_000);
        token_y.mint(&bob, &5_000);

        let amm_id = env.register(ConstantProductAmm, ());
        let amm = ConstantProductAmmClient::new(&env, &amm_id);
        amm.initialize(&token_x_id, &token_y_id);

        Fixture {
            env,
            token_x,
            token_y,
            amm,
            alice,
            bob,
        }
    }

    #[test]
    fn add_initial_liquidity_mints_lp_tokens() {
        let f = setup();

        let minted = f.amm.add_liquidity(&f.alice, &2_000, &2_000);

        // sqrt(2_000 * 2_000) = 2_000 shares exist; MINIMUM_LIQUIDITY of them
        // are locked and the provider gets the rest.
        assert_eq!(minted, 2_000 - MINIMUM_LIQUIDITY);
        assert_eq!(f.amm.lp_balance(&f.alice), 1_000);
        assert_eq!(f.amm.total_supply(), 2_000);
        assert_eq!(f.token_x.balance(&f.alice), 8_000);
        assert_eq!(f.token_y.balance(&f.alice), 8_000);

        let (reserve_x, reserve_y) = f.amm.reserves();
        assert_eq!(reserve_x, 2_000);
        assert_eq!(reserve_y, 2_000);
    }

    #[test]
    fn first_deposit_that_cannot_cover_the_minimum_is_rejected() {
        let f = setup();

        // 1 unit of each token is the deposit from the donation-attack report.
        // sqrt(1 * 1) = 1 and sqrt(1_000 * 1_000) = sqrt(500 * 2_000) = 1_000
        // do not exceed MINIMUM_LIQUIDITY, so nothing is left for the provider.
        for (amount_x, amount_y) in [(1, 1), (1_000, 1_000), (500, 2_000)] {
            assert_eq!(
                f.amm.try_add_liquidity(&f.alice, &amount_x, &amount_y),
                Err(Ok(AmmError::InvalidAmount))
            );
            assert_lock_released(&f);
        }
        assert_eq!(f.amm.total_supply(), 0);
        assert_eq!(f.amm.lp_balance(&f.alice), 0);
        assert_eq!(f.amm.reserves(), (0, 0));
        assert_eq!(f.token_x.balance(&f.alice), 10_000);
        assert_eq!(f.token_y.balance(&f.alice), 10_000);

        // The smallest viable first deposit leaves the provider with one share.
        assert_eq!(f.amm.add_liquidity(&f.alice, &1_001, &1_001), 1);
        assert_eq!(f.amm.total_supply(), 1_001);
    }

    #[test]
    fn locked_minimum_liquidity_can_never_be_withdrawn() {
        let f = setup();
        f.amm.add_liquidity(&f.alice, &2_000, &2_000);

        // The locked shares are in the supply but on nobody's balance.
        assert_eq!(
            f.amm.total_supply() - f.amm.lp_balance(&f.alice),
            MINIMUM_LIQUIDITY
        );

        // Alice redeems everything she holds...
        assert_eq!(f.amm.remove_liquidity(&f.alice, &1_000), (1_000, 1_000));
        assert_eq!(f.amm.lp_balance(&f.alice), 0);

        // ...and the pool keeps the locked shares and the reserves behind them.
        assert_eq!(f.amm.total_supply(), MINIMUM_LIQUIDITY);
        assert_eq!(f.amm.reserves(), (1_000, 1_000));

        // No account can burn them, so they cannot be pulled out.
        assert_eq!(
            f.amm.try_remove_liquidity(&f.alice, &1),
            Err(Ok(AmmError::InsufficientLpBalance))
        );
        assert_eq!(
            f.amm.try_remove_liquidity(&f.bob, &MINIMUM_LIQUIDITY),
            Err(Ok(AmmError::InsufficientLpBalance))
        );
        assert_eq!(f.amm.reserves(), (1_000, 1_000));
    }

    #[test]
    fn first_provider_cannot_drain_the_pool_with_a_donation() {
        let f = setup();
        let donation: i128 = 999_000;

        // The attacker is alice. Give her enough to fund the whole attack.
        f.token_x.mint(&f.alice, &1_000_000);
        f.token_y.mint(&f.alice, &1_000_000);
        let attacker_x_before = f.token_x.balance(&f.alice);
        let attacker_y_before = f.token_y.balance(&f.alice);

        // 1. Smallest first deposit the AMM accepts: the attacker gets 1 share
        //    and the other 1_000 are locked. Before the fix, 1 unit of each
        //    token minted the whole supply to the attacker.
        assert_eq!(f.amm.add_liquidity(&f.alice, &1_001, &1_001), 1);
        assert_eq!(f.amm.total_supply(), 1 + MINIMUM_LIQUIDITY);

        // 2. Donate straight to the contract to inflate what one share is worth
        //    (kept 1:1 so the victim can still deposit at the pool's ratio).
        f.token_x.transfer(&f.alice, &f.amm.address, &donation);
        f.token_y.transfer(&f.alice, &f.amm.address, &donation);
        assert_eq!(f.amm.reserves(), (1_000_001, 1_000_001));

        // 3. A victim deposits. Their share rounds down to 1 of 1_002.
        assert_eq!(f.amm.add_liquidity(&f.bob, &1_998, &1_998), 1);

        // 4. The attacker cashes out everything they can.
        let (out_x, out_y) = f.amm.remove_liquidity(&f.alice, &1);

        // The donation is stuck in the pool behind the locked shares, so the
        // attack costs far more than it can ever take from the victim.
        assert!(out_x < donation / 100 && out_y < donation / 100);
        assert!(f.token_x.balance(&f.alice) < attacker_x_before - donation / 2);
        assert!(f.token_y.balance(&f.alice) < attacker_y_before - donation / 2);
        let (reserve_x, reserve_y) = f.amm.reserves();
        assert!(reserve_x > donation && reserve_y > donation);
        assert_eq!(f.amm.total_supply(), 1 + MINIMUM_LIQUIDITY);
    }

    #[test]
    fn add_liquidity_requires_exact_ratio() {
        let f = setup();

        f.amm.add_liquidity(&f.alice, &2_000, &2_000);
        let _ = f
            .amm
            .try_add_liquidity(&f.alice, &1_000, &2_000)
            .unwrap_err();
    }

    #[test]
    fn add_liquidity_rejects_an_active_lock_without_moving_tokens() {
        let f = setup();
        f.amm.add_liquidity(&f.alice, &2_000, &2_000);
        f.env.as_contract(&f.amm.address, || {
            f.env.storage().temporary().set(&DataKey::Entered, &true);
        });

        assert_eq!(
            f.amm.try_add_liquidity(&f.bob, &1_000, &1_000),
            Err(Ok(AmmError::Reentrancy))
        );
        assert_eq!(f.amm.reserves(), (2_000, 2_000));
        assert_eq!(f.amm.total_supply(), 2_000);
        assert_eq!(f.amm.lp_balance(&f.bob), 0);
        assert_eq!(f.token_x.balance(&f.bob), 5_000);
        assert_eq!(f.token_y.balance(&f.bob), 5_000);

        // A rejected call must not release a lock that it does not own.
        f.env.as_contract(&f.amm.address, || {
            assert_eq!(
                f.env.storage().temporary().get(&DataKey::Entered),
                Some(true)
            );
            f.env.storage().temporary().remove(&DataKey::Entered);
        });
        assert_eq!(f.amm.add_liquidity(&f.bob, &1_000, &1_000), 1_000);
        assert_lock_released(&f);
    }

    #[test]
    fn remove_liquidity_rejects_an_active_lock_without_moving_tokens() {
        let f = setup();
        f.amm.add_liquidity(&f.alice, &6_000, &6_000);
        f.env.as_contract(&f.amm.address, || {
            f.env.storage().temporary().set(&DataKey::Entered, &true);
        });

        assert_eq!(
            f.amm.try_remove_liquidity(&f.alice, &1_000),
            Err(Ok(AmmError::Reentrancy))
        );
        assert_eq!(f.amm.lp_balance(&f.alice), 6_000 - MINIMUM_LIQUIDITY);
        assert_eq!(f.amm.total_supply(), 6_000);
        assert_eq!(f.amm.reserves(), (6_000, 6_000));
        assert_eq!(f.token_x.balance(&f.alice), 4_000);
        assert_eq!(f.token_y.balance(&f.alice), 4_000);

        f.env.as_contract(&f.amm.address, || {
            f.env.storage().temporary().remove(&DataKey::Entered);
        });
        assert_eq!(f.amm.remove_liquidity(&f.alice, &1_000), (1_000, 1_000));
        assert_lock_released(&f);
    }

    #[test]
    fn liquidity_entry_points_share_one_lock() {
        let f = setup();
        f.amm.add_liquidity(&f.alice, &6_000, &6_000);
        f.env.as_contract(&f.amm.address, || {
            f.env.storage().temporary().set(&DataKey::Entered, &true);
        });

        // Every reserve-changing entry point refuses to run while the shared
        // lock is held, so a nested call cannot price against half-updated
        // reserves or mint LP shares twice.
        assert_eq!(
            f.amm.try_add_liquidity(&f.bob, &1_000, &1_000),
            Err(Ok(AmmError::Reentrancy))
        );
        assert_eq!(
            f.amm.try_remove_liquidity(&f.alice, &1_000),
            Err(Ok(AmmError::Reentrancy))
        );
        assert_eq!(
            f.amm.try_swap(&f.bob, &f.token_x.address, &1_000, &0),
            Err(Ok(AmmError::Reentrancy))
        );
        assert_eq!(f.amm.reserves(), (6_000, 6_000));
        assert_eq!(f.amm.total_supply(), 6_000);
        assert_eq!(f.amm.lp_balance(&f.bob), 0);

        f.env.as_contract(&f.amm.address, || {
            f.env.storage().temporary().remove(&DataKey::Entered);
        });
        assert_eq!(f.amm.add_liquidity(&f.bob, &1_000, &1_000), 1_000);
        assert_lock_released(&f);
    }

    #[test]
    fn add_liquidity_releases_the_lock_after_a_rejected_deposit() {
        let f = setup();
        f.amm.add_liquidity(&f.alice, &2_000, &2_000);

        assert_eq!(
            f.amm.try_add_liquidity(&f.bob, &1_000, &2_000),
            Err(Ok(AmmError::RatioMismatch))
        );
        assert_lock_released(&f);
        assert_eq!(f.amm.reserves(), (2_000, 2_000));
        assert_eq!(f.amm.total_supply(), 2_000);
        assert_eq!(f.amm.lp_balance(&f.bob), 0);
        assert_eq!(f.token_x.balance(&f.bob), 5_000);
        assert_eq!(f.token_y.balance(&f.bob), 5_000);

        // The pool is still usable after the rejected deposit.
        assert_eq!(f.amm.add_liquidity(&f.bob, &1_000, &1_000), 1_000);
        assert_lock_released(&f);
    }

    #[test]
    fn add_liquidity_finalizes_lp_state_before_the_token_transfers() {
        let f = setup();
        // The token records the AMM's LP balance from inside the transfer.
        f.token_x.observe_amm(&f.amm.address);

        let minted = f.amm.add_liquidity(&f.alice, &2_000, &2_000);

        assert_eq!(minted, 1_000);
        // The LP accounting was already finalized when the external call ran.
        // Transferring before the mint would still read 0 here.
        assert_eq!(f.token_x.observed_lp_balance(), 1_000);
        assert_eq!(f.amm.total_supply(), 2_000);
        assert_eq!(f.amm.lp_balance(&f.alice), 1_000);
        assert_eq!(f.amm.reserves(), (2_000, 2_000));
        assert_lock_released(&f);
    }

    #[test]
    fn token_callbacks_are_rejected_during_add_liquidity() {
        // A hookable token must not be able to re-enter the AMM from the
        // reserve read or from either transfer of a deposit.
        for stage in [1, 2] {
            let f = setup();
            f.token_x
                .set_hook(&f.amm.address, &f.bob, &f.token_x.address, &stage);

            let minted = f.amm.add_liquidity(&f.alice, &2_000, &2_000);

            assert_eq!(minted, 1_000);
            assert_eq!(f.token_x.rejected_callbacks(), 1);
            assert_eq!(f.amm.total_supply(), 2_000);
            assert_eq!(f.amm.lp_balance(&f.alice), 1_000);
            assert_eq!(f.amm.reserves(), (2_000, 2_000));
            assert_lock_released(&f);
        }
    }

    #[test]
    fn swap_applies_fee_and_price_impact() {
        let f = setup();

        f.amm.add_liquidity(&f.alice, &10_000, &10_000);

        let out = f.amm.swap(&f.bob, &f.token_x.address, &1_000, &900);

        assert_eq!(out, 906);
        assert_eq!(f.token_y.balance(&f.bob), 5_906);
        assert_eq!(f.token_x.balance(&f.bob), 4_000);

        let (reserve_x, reserve_y) = f.amm.reserves();
        assert_eq!(reserve_x, 11_000);
        assert_eq!(reserve_y, 9_094);
    }

    fn assert_lock_released(f: &Fixture) {
        f.env.as_contract(&f.amm.address, || {
            assert!(!f.env.storage().temporary().has(&DataKey::Entered));
        });
    }

    #[test]
    fn swap_rejects_an_active_lock_without_moving_tokens() {
        let f = setup();
        f.amm.add_liquidity(&f.alice, &10_000, &10_000);
        f.env.as_contract(&f.amm.address, || {
            f.env.storage().temporary().set(&DataKey::Entered, &true);
        });

        assert_eq!(
            f.amm.try_swap(&f.bob, &f.token_x.address, &1_000, &0),
            Err(Ok(AmmError::Reentrancy))
        );
        assert_eq!(f.amm.reserves(), (10_000, 10_000));
        assert_eq!(f.token_x.balance(&f.bob), 5_000);
        assert_eq!(f.token_y.balance(&f.bob), 5_000);
        f.env.as_contract(&f.amm.address, || {
            assert_eq!(
                f.env.storage().temporary().get(&DataKey::Entered),
                Some(true)
            );
            f.env.storage().temporary().remove(&DataKey::Entered);
        });
        assert_eq!(f.amm.swap(&f.bob, &f.token_x.address, &1_000, &900), 906);
        assert_lock_released(&f);
    }

    #[test]
    fn swap_guard_releases_on_early_return() {
        let f = setup();
        f.env.as_contract(&f.amm.address, || {
            let result: Result<(), AmmError> = (|| {
                let _guard = AmmGuard::enter(&f.env)?;
                assert_eq!(
                    f.env.storage().temporary().get(&DataKey::Entered),
                    Some(true)
                );
                assert!(matches!(AmmGuard::enter(&f.env), Err(AmmError::Reentrancy)));
                Err(AmmError::InvalidAmount)
            })();
            assert_eq!(result, Err(AmmError::InvalidAmount));
            assert!(!f.env.storage().temporary().has(&DataKey::Entered));
        });
    }

    #[test]
    fn failed_swaps_leave_the_pool_usable() {
        let f = setup();
        f.amm.add_liquidity(&f.alice, &10_000, &10_000);
        assert_eq!(
            f.amm.try_swap(&f.bob, &f.token_x.address, &0, &0),
            Err(Ok(AmmError::InvalidAmount))
        );
        assert_lock_released(&f);
        assert_eq!(
            f.amm.try_swap(&f.bob, &f.token_x.address, &1_000, &1_000),
            Err(Ok(AmmError::InsufficientOutputAmount))
        );
        assert_lock_released(&f);
        // Input transfer fails after the lock has been acquired.
        assert!(f
            .amm
            .try_swap(&f.bob, &f.token_x.address, &6_000, &0)
            .is_err());
        assert_lock_released(&f);
        assert_eq!(f.amm.reserves(), (10_000, 10_000));
        assert_eq!(f.token_x.balance(&f.bob), 5_000);
        assert_eq!(f.token_y.balance(&f.bob), 5_000);
        assert_eq!(f.amm.swap(&f.bob, &f.token_x.address, &1_000, &900), 906);
        assert_lock_released(&f);
        assert!(f.amm.swap(&f.bob, &f.token_y.address, &1_000, &0) > 0);
        assert_lock_released(&f);
    }

    #[test]
    fn token_callbacks_are_rejected_during_reserve_reads_and_both_transfers() {
        // Cover either token's balance hook, input transfer, and output transfer.
        for stage in [1, 2] {
            for hook_input in [true, false] {
                let f = setup();
                f.amm.add_liquidity(&f.alice, &10_000, &10_000);
                let hook_token = if hook_input { &f.token_x } else { &f.token_y };
                hook_token.set_hook(&f.amm.address, &f.bob, &f.token_x.address, &stage);
                assert_eq!(f.amm.swap(&f.bob, &f.token_x.address, &1_000, &900), 906);
                assert_eq!(hook_token.rejected_callbacks(), 1);
                assert_lock_released(&f);
                hook_token.set_hook(&f.amm.address, &f.bob, &f.token_x.address, &0);
                assert_eq!(f.amm.reserves(), (11_000, 9_094));
                assert_eq!(f.token_x.balance(&f.bob), 4_000);
                assert_eq!(f.token_y.balance(&f.bob), 5_906);
            }
        }
    }

    #[test]
    fn failed_output_transfer_rolls_back_input_and_releases_lock() {
        let f = setup();
        f.amm.add_liquidity(&f.alice, &10_000, &10_000);
        f.token_y.fail_transfers(&true);
        assert!(f
            .amm
            .try_swap(&f.bob, &f.token_x.address, &1_000, &900)
            .is_err());
        assert_lock_released(&f);
        assert_eq!(f.amm.reserves(), (10_000, 10_000));
        assert_eq!(f.token_x.balance(&f.bob), 5_000);
        assert_eq!(f.token_y.balance(&f.bob), 5_000);
        f.token_y.fail_transfers(&false);
        assert_eq!(f.amm.swap(&f.bob, &f.token_x.address, &1_000, &900), 906);
        assert_lock_released(&f);
    }

    #[test]
    fn remove_liquidity_returns_proportional_amounts() {
        let f = setup();

        f.amm.add_liquidity(&f.alice, &6_000, &6_000);
        f.amm.add_liquidity(&f.bob, &3_000, &3_000);

        let (returned_x, returned_y) = f.amm.remove_liquidity(&f.bob, &1_000);

        assert_eq!(returned_x, 1_000);
        assert_eq!(returned_y, 1_000);
        assert_eq!(f.amm.lp_balance(&f.bob), 2_000);
        assert_eq!(f.amm.total_supply(), 8_000);
        assert_eq!(f.token_x.balance(&f.bob), 3_000);
        assert_eq!(f.token_y.balance(&f.bob), 3_000);
    }

    #[test]
    fn snapshot_reserves_after_lp_mint_and_swap() {
        let f = setup();

        let minted = f.amm.add_liquidity(&f.alice, &2_000, &2_000);
        insta::assert_snapshot!(
            "reserves_after_lp_mint",
            format!(
                "minted: {}\nreserves: {:?}\ntotal_supply: {}\nlp_balance: {}",
                minted,
                f.amm.reserves(),
                f.amm.total_supply(),
                f.amm.lp_balance(&f.alice)
            )
        );

        let amount_out = f.amm.swap(&f.bob, &f.token_x.address, &100, &0);
        insta::assert_snapshot!(
            "reserves_after_swap",
            format!(
                "amount_out: {}\nreserves: {:?}\ntotal_supply: {}\nlp_balance: {}",
                amount_out,
                f.amm.reserves(),
                f.amm.total_supply(),
                f.amm.lp_balance(&f.alice)
            )
        );
    }
}

#[cfg(test)]
mod prop_test;
