pub mod parallel_tests;
/// Soroban Integration Test Library
///
/// This library provides shared modules for integration testing including
/// test data generators, parallel test utilities, and common test infrastructure.
pub mod test_data_generators;

pub use test_data_generators::{
    AccessControlScenario, ContractDataGenerator, GeneratorConfig, GovernanceScenario,
    LendingScenario, NftMetadata, ScenarioDataGenerator, StakingScenario, SwapScenario,
    TokenMetadata,
};

#[allow(unused_imports)]
pub use parallel_tests::*;
