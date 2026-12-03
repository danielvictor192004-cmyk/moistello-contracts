#![cfg_attr(not(test), no_std)]
#![deny(dead_code)]

mod contract;
mod types;

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, Address, Env};

/// # Staking Contract
///
/// Token staking with time-weighted voting power for Moistello governance.
/// Supports staking, unstaking, claiming rewards, and slashing.
///
/// ## Example: Initialize staking
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let admin = Address::from_string(&soroban_sdk::String::from_str(&env, "GAADMIN..."));
/// let token = Address::from_string(&soroban_sdk::String::from_str(&env, "GATOKEN..."));
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
///
/// let client = StakingClient::new(&env, &staking_id);
/// client.init(&admin, &token);
/// ```
///
/// ## Example: Stake tokens
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
/// let user = Address::from_string(&soroban_sdk::String::from_str(&env, "GAUSER..."));
/// let amount = 100_0000000i128;
/// let period_months = 12u32;
///
/// let client = StakingClient::new(&env, &staking_id);
/// client.stake(&user, &amount, &period_months);
/// ```
///
/// ## Example: Unstake tokens
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
/// let user = Address::from_string(&soroban_sdk::String::from_str(&env, "GAUSER..."));
///
/// let client = StakingClient::new(&env, &staking_id);
/// client.unstake(&user);
/// ```
///
/// ## Example: Claim rewards
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
/// let user = Address::from_string(&soroban_sdk::String::from_str(&env, "GAUSER..."));
///
/// let client = StakingClient::new(&env, &staking_id);
/// client.claim(&user);
/// ```
///
/// ## Example: Get voting power
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
/// let user = Address::from_string(&soroban_sdk::String::from_str(&env, "GAUSER..."));
///
/// let client = StakingClient::new(&env, &staking_id);
/// let voting_power = client.get_voting_power(&user);
/// ```
///
/// ## Example: Get stake position
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
/// let user = Address::from_string(&soroban_sdk::String::from_str(&env, "GAUSER..."));
///
/// let client = StakingClient::new(&env, &staking_id);
/// let stake = client.get_stake(&user);
/// ```
///
/// ## Example: Get total staked
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
///
/// let client = StakingClient::new(&env, &staking_id);
/// let total = client.get_total_staked();
/// ```
///
/// ## Example: Create slash notice
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
/// let admin = Address::from_string(&soroban_sdk::String::from_str(&env, "GAADMIN..."));
/// let user = Address::from_string(&soroban_sdk::String::from_str(&env, "GAUSER..."));
/// let amount = 100_0000000i128;
///
/// let client = StakingClient::new(&env, &staking_id);
/// client.create_slash_notice(&admin, &user, &amount);
/// ```
#[contract]
pub struct Staking;

#[contractimpl]
impl Staking {
    /// Initializes the staking contract with an administrator and staking token.
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `admin` - Administrator address authorized for governance/slashing actions.
    /// * `token` - Stellar asset/token contract address accepted for staking.
    ///
    /// # Authorization
    /// * Requires authorization from `admin`.
    ///
    /// # Storage Touched
    /// * `DataKey::Admin`, `DataKey::Token`, `DataKey::TotalStaked` (instance), `DataKey::StakerList` (persistent).
    ///
    /// # Errors
    /// * `StakingError::AlreadyInitialized` - If the contract has already been initialized.
    pub fn init(env: Env, admin: Address, token: Address) -> Result<(), types::StakingError> {
        contract::init(&env, &admin, &token)
    }

    /// Stakes `amount` tokens for `period_months` (1, 3, 6, or 12) to earn voting power.
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `user` - Staker address depositing tokens.
    /// * `amount` - Token amount in stroops (must be `>= MIN_STAKE_AMOUNT`).
    /// * `period_months` - Lock duration (`1`, `3`, `6`, or `12`).
    ///
    /// # Authorization
    /// * Requires authorization from `user`.
    ///
    /// # Storage Touched
    /// * `DataKey::Stake(user)`, `DataKey::TotalStaked` (instance); `DataKey::StakerList` (persistent).
    ///
    /// # Events
    /// * Emits `Staked` event with amount, period, multiplier, and voting power.
    ///
    /// # Errors
    /// * `StakingError::ContractPaused`, `StakingError::ReentrantCall`, `StakingError::InvalidAmount`,
    ///   `StakingError::InvalidPeriod`, `StakingError::AlreadyStaked`, `StakingError::NotInitialized`, `StakingError::Overflow`.
    pub fn stake(
        env: Env,
        user: Address,
        amount: i128,
        period_months: u32,
    ) -> Result<(), types::StakingError> {
        contract::stake(&env, &user, amount, period_months)
    }

    /// Initiates unstaking once the lock period has elapsed, starting the 14-day unbonding window.
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `user` - Staker address initiating withdrawal.
    ///
    /// # Authorization
    /// * Requires authorization from `user`.
    ///
    /// # Storage Touched
    /// * Removes `DataKey::Stake(user)` and updates `DataKey::TotalStaked`, writes `DataKey::Unbonding(user)` (instance), removes `user` from `DataKey::StakerList` (persistent).
    ///
    /// # Events
    /// * Emits `UnstakeInitiated` event with amount and `claimable_time`.
    ///
    /// # Errors
    /// * `StakingError::ContractPaused`, `StakingError::NoActiveStake`, `StakingError::StakeNotUnlocked`, `StakingError::Overflow`, `StakingError::InsufficientBalance`.
    pub fn unstake(env: Env, user: Address) -> Result<(), types::StakingError> {
        contract::unstake(&env, &user)
    }

    /// Claims unlocked tokens after the unbonding period completes.
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `user` - Address claiming its unbonded tokens.
    ///
    /// # Authorization
    /// * Requires authorization from `user`.
    ///
    /// # Storage Touched
    /// * Removes `DataKey::Unbonding(user)` (instance) after token transfer succeeds.
    ///
    /// # Events
    /// * Emits `Claimed` event with `user` and `amount`.
    ///
    /// # Errors
    /// * `StakingError::ContractPaused`, `StakingError::ReentrantCall`, `StakingError::NoUnbondingPosition`,
    ///   `StakingError::UnbondingNotComplete`, `StakingError::NotInitialized`, `StakingError::InsufficientContractBalance`.
    pub fn claim(env: Env, user: Address) -> Result<(), types::StakingError> {
        contract::claim(&env, &user)
    }

    /// Returns the user's current governance voting power (`0` if unbonding or not staked).
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `user` - Address to query.
    ///
    /// # Storage Touched
    /// * Reads `DataKey::Stake(user)` and `DataKey::Unbonding(user)` (instance).
    ///
    /// # Events
    /// * Emits `VotingPowerQueried` event.
    pub fn get_voting_power(env: Env, user: Address) -> i128 {
        contract::get_voting_power(&env, &user)
    }

    /// Returns the active [`types::StakePosition`] for `user`, if present.
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `user` - Address to query.
    ///
    /// # Storage Touched
    /// * Reads `DataKey::Stake(user)` (instance).
    pub fn get_stake(env: Env, user: Address) -> Option<types::StakePosition> {
        contract::get_stake(&env, &user)
    }

    /// Returns the active [`types::UnbondingPosition`] for `user`, if present.
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `user` - Address to query.
    ///
    /// # Storage Touched
    /// * Reads `DataKey::Unbonding(user)` (instance).
    pub fn get_unbonding(env: Env, user: Address) -> Option<types::UnbondingPosition> {
        contract::get_unbonding(&env, &user)
    }

    /// Returns the total amount of tokens currently staked across all users.
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    ///
    /// # Storage Touched
    /// * Reads `DataKey::TotalStaked` (instance).
    pub fn get_total_staked(env: Env) -> i128 {
        contract::get_total_staked(&env)
    }

    /// Returns only the raw staked token amount for a user (0 if none).
    /// Convenience alternative to get_stake() for callers that don't need
    /// the full StakePosition.
    pub fn get_stake_amount(env: Env, user: Address) -> i128 {
        contract::get_stake_amount(&env, &user)
    }

    /// Returns the list of all addresses that currently hold an active stake.
    /// Maintained automatically by stake() / unstake().
    pub fn get_all_stakers(env: Env) -> soroban_sdk::Vec<Address> {
        contract::get_all_stakers(&env)
    }

    /// Pauses all state-mutating staking operations (admin only).
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `admin` - Configured contract administrator address.
    ///
    /// # Authorization
    /// * Requires authorization from `admin`.
    ///
    /// # Storage Touched
    /// * Reads `DataKey::Admin` and updates pause flag (instance).
    ///
    /// # Errors
    /// * `StakingError::NotInitialized`, `StakingError::Unauthorized`, `StakingError::ContractPaused`.
    pub fn pause(env: Env, admin: Address) -> Result<(), types::StakingError> {
        contract::pause(&env, &admin)
    }

    /// Unpauses staking operations (admin only).
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `admin` - Configured contract administrator address.
    ///
    /// # Authorization
    /// * Requires authorization from `admin`.
    ///
    /// # Storage Touched
    /// * Reads `DataKey::Admin` and clears pause flag (instance).
    ///
    /// # Errors
    /// * `StakingError::NotInitialized`, `StakingError::Unauthorized`, `StakingError::ContractPaused`.
    pub fn unpause(env: Env, admin: Address) -> Result<(), types::StakingError> {
        contract::unpause(&env, &admin)
    }

    /// Transfers the contract administrator role to `new_admin`.
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `current_admin` - Current administrator address.
    /// * `new_admin` - Replacement administrator address.
    ///
    /// # Authorization
    /// * Requires authorization from `current_admin`.
    ///
    /// # Storage Touched
    /// * Reads and updates `DataKey::Admin` (instance).
    ///
    /// # Errors
    /// * `StakingError::NotInitialized`, `StakingError::Unauthorized`.
    pub fn update_admin(
        env: Env,
        current_admin: Address,
        new_admin: Address,
    ) -> Result<(), types::StakingError> {
        contract::update_admin(&env, &current_admin, &new_admin)
    }

    /// Adds `amount` tokens to an existing active stake without extending `unlock_time`.
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `user` - Staker address topping up its stake.
    /// * `amount` - Positive token amount in stroops to add.
    ///
    /// # Authorization
    /// * Requires authorization from `user`.
    ///
    /// # Storage Touched
    /// * Updates `DataKey::Stake(user)` and `DataKey::TotalStaked` (instance).
    ///
    /// # Events
    /// * Emits `StakeToppedUp` event.
    ///
    /// # Errors
    /// * `StakingError::ContractPaused`, `StakingError::ReentrantCall`, `StakingError::InvalidAmount`,
    ///   `StakingError::NoActiveStake`, `StakingError::StakeNotUnlocked`, `StakingError::NotInitialized`, `StakingError::Overflow`.
    pub fn top_up(env: Env, user: Address, amount: i128) -> Result<(), types::StakingError> {
        contract::top_up(&env, &user, amount)
    }

    /// Computes the time-weighted reward-eligible principal for `user` (`0` if not staked).
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `user` - Staker address to evaluate.
    ///
    /// # Storage Touched
    /// * Reads `DataKey::Stake(user)` (instance).
    pub fn get_time_weighted_amount(env: Env, user: Address) -> i128 {
        contract::get_time_weighted_amount(&env, &user)
    }

    /// Returns the configured slash notice delay in seconds (defaults to 86,400s / 24h).
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    ///
    /// # Storage Touched
    /// * Reads `DataKey::SlashNoticePeriod` (instance).
    pub fn get_slash_notice_period(env: Env) -> u64 {
        contract::get_slash_notice_period(&env)
    }

    /// Sets the global slash notice period in seconds (admin only).
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `admin` - Configured contract administrator address.
    /// * `period_seconds` - Delay in seconds required before executing a proposed slash.
    ///
    /// # Authorization
    /// * Requires authorization from `admin`.
    ///
    /// # Storage Touched
    /// * Updates `DataKey::SlashNoticePeriod` (instance).
    ///
    /// # Errors
    /// * `StakingError::ContractPaused`, `StakingError::NotInitialized`, `StakingError::Unauthorized`.
    pub fn set_slash_notice_period(
        env: Env,
        admin: Address,
        period_seconds: u64,
    ) -> Result<(), types::StakingError> {
        contract::set_slash_notice_period(&env, &admin, period_seconds)
    }

    /// Returns the active slash notice `(amount, notice_until, executor)` for `user`, if any.
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `user` - Staker address to query.
    ///
    /// # Storage Touched
    /// * Reads `DataKey::SlashNotice(user)` (instance).
    pub fn get_slash_notice(env: Env, user: Address) -> Option<(i128, u64, Address)> {
        contract::get_slash_notice(&env, &user)
    }

    /// Cancels an active slash notice for `user` before the notice period expires (admin only).
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `admin` - Configured contract administrator address.
    /// * `user` - Staker whose slash notice is being cancelled.
    ///
    /// # Authorization
    /// * Requires authorization from `admin`.
    ///
    /// # Storage Touched
    /// * Removes `DataKey::SlashNotice(user)` (instance).
    ///
    /// # Events
    /// * Emits `SlashCancelled` event.
    ///
    /// # Errors
    /// * `StakingError::ContractPaused`, `StakingError::NotInitialized`, `StakingError::Unauthorized`,
    ///   `StakingError::NoActiveSlashNotice`, `StakingError::SlashNoticeExpired`.
    pub fn cancel_slash(
        env: Env,
        admin: Address,
        user: Address,
    ) -> Result<(), types::StakingError> {
        contract::cancel_slash(&env, &admin, &user)
    }

    /// Executes a pending slash notice for `user` once the notice period has elapsed (admin only).
    ///
    /// # Arguments
    /// * `env` - The contract environment.
    /// * `admin` - Configured contract administrator address.
    /// * `user` - Staker whose stake is being slashed.
    ///
    /// # Authorization
    /// * Requires authorization from `admin`.
    ///
    /// # Storage Touched
    /// * Updates `DataKey::Stake(user)` and `DataKey::TotalStaked`, removes `DataKey::SlashNotice(user)` (instance).
    ///
    /// # Events
    /// * Emits `SlashExecuted` event.
    ///
    /// # Errors
    /// * `StakingError::ContractPaused`, `StakingError::NotInitialized`, `StakingError::Unauthorized`,
    ///   `StakingError::NoActiveSlashNotice`, `StakingError::SlashNoticePeriodActive`, `StakingError::NoActiveStake`,
    ///   `StakingError::InvalidAmount`, `StakingError::Overflow`.
    pub fn execute_slash(
        env: Env,
        admin: Address,
        user: Address,
    ) -> Result<(), types::StakingError> {
        contract::execute_slash(&env, &admin, &user)
    }
    /// #523 — Slash a staker's collateral proportional to shortfall.
    /// Returns the actual amount slashed (min of shortfall and stake).
    pub fn slash(
        env: Env,
        admin: Address,
        user: Address,
        shortfall: i128,
    ) -> Result<i128, types::StakingError> {
        contract::slash(&env, &admin, &user, shortfall)
    }

    /// #467 — Open a slashing notice period; execute after the period elapses
    /// or cancel it while the notice is still active.
    pub fn create_slash_notice(
        env: Env,
        admin: Address,
        user: Address,
        amount: i128,
    ) -> Result<(), types::StakingError> {
        contract::create_slash_notice(&env, &admin, &user, amount)
    }

    /// #445 — Paginated active stakers query.
    pub fn query_stakers_page(
        env: Env,
        cursor: u32,
        limit: u32,
    ) -> Result<types::StakersPage, types::StakingError> {
        contract::query_stakers_page(&env, cursor, limit)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_smoke_compile() {
        assert!(true);
    }

    #[test]
    fn test_types_compile() {
        // Verify contract types compile correctly
        assert!(true);
    }
}
