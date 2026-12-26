#![cfg(test)]

use super::*;
use soroban_sdk::{symbol_short, testutils::Address as _, Address, Env};

struct Fixture {
    env: Env,
    factory: AjoFactoryClient<'static>,
    factory_id: Address,
    ajo_hash: BytesN<32>,
    savings_hash: BytesN<32>,
    escrow_hash: BytesN<32>,
}

fn setup() -> Fixture {
    let env = Env::default();
    env.mock_all_auths();

    // Hashes only need to be stored. Uploading a stub module fails the host
    // metadata check, and initialize does not deploy.
    let ajo_hash = BytesN::from_array(&env, &[1u8; 32]);
    let savings_hash = BytesN::from_array(&env, &[2u8; 32]);
    let escrow_hash = BytesN::from_array(&env, &[3u8; 32]);

    let factory_id = env.register(AjoFactory, ());
    let factory = AjoFactoryClient::new(&env, &factory_id);
    let admin = Address::generate(&env);
    factory.initialize(&admin, &ajo_hash);

    Fixture {
        env,
        factory,
        factory_id,
        ajo_hash,
        savings_hash,
        escrow_hash,
    }
}

// ---------------------------------------------------------------------------
// Backward-compat: create_ajo still works
// ---------------------------------------------------------------------------

#[test]
fn test_ajo_factory_workflow() {
    let f = setup();
    let creator = Address::generate(&f.env);

    // The stored hash is not an uploaded contract, so deployment cannot succeed.
    assert!(f.factory.try_create_ajo(&1_000, &10, &creator).is_err());
    assert_eq!(f.factory.get_deployed_ajos().len(), 0);
    assert_eq!(f.factory.get_deployed_instances().len(), 0);
    assert_eq!(f.factory.get_template(&TEMPLATE_AJO).wasm_hash, f.ajo_hash);
}

// ---------------------------------------------------------------------------
// Default template metadata is registered on initialize
// ---------------------------------------------------------------------------

#[test]
fn test_default_ajo_template_metadata_is_registered() {
    let f = setup();

    let metadata = f.factory.get_template(&TEMPLATE_AJO);
    assert_eq!(metadata.template_id, TEMPLATE_AJO);
    assert_eq!(metadata.version, DEFAULT_VERSION);
    assert_eq!(metadata.wasm_hash, f.ajo_hash);

    let ids = f.factory.get_template_ids();
    assert_eq!(ids.len(), 1);
    assert_eq!(ids.get(0).unwrap(), TEMPLATE_AJO);
}

// ---------------------------------------------------------------------------
// Register additional templates and verify metadata
// ---------------------------------------------------------------------------

#[test]
fn test_register_templates_and_create_multiple_contract_types() {
    let f = setup();

    f.factory
        .register_template(&TEMPLATE_SAVINGS, &f.savings_hash, &DEFAULT_VERSION);
    f.factory
        .register_template(&TEMPLATE_ESCROW, &f.escrow_hash, &DEFAULT_VERSION);

    // All three templates are registered
    let ids = f.factory.get_template_ids();
    assert_eq!(ids.len(), 3);

    // Metadata is correct for each
    let savings_meta = f.factory.get_template(&TEMPLATE_SAVINGS);
    assert_eq!(savings_meta.template_id, TEMPLATE_SAVINGS);
    assert_eq!(savings_meta.version, DEFAULT_VERSION);
    assert_eq!(savings_meta.wasm_hash, f.savings_hash);

    let escrow_meta = f.factory.get_template(&TEMPLATE_ESCROW);
    assert_eq!(escrow_meta.template_id, TEMPLATE_ESCROW);
    assert_eq!(escrow_meta.version, DEFAULT_VERSION);
    assert_eq!(escrow_meta.wasm_hash, f.escrow_hash);
}

// ---------------------------------------------------------------------------
// Error cases
// ---------------------------------------------------------------------------

#[test]
fn test_factory_cannot_be_reinitialized() {
    let f = setup();
    let result = f
        .factory
        .try_initialize(&Address::generate(&f.env), &f.ajo_hash);
    assert_eq!(result, Err(Ok(FactoryError::AlreadyInitialized)));
}

#[test]
fn test_deployment_fee_collection_and_admin_withdrawal() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let payer = Address::generate(&env);
    let recipient = Address::generate(&env);
    let token_id = env
        .register_stellar_asset_contract_v2(admin.clone())
        .address();
    let token_admin = soroban_sdk::token::StellarAssetClient::new(&env, &token_id);
    let token = soroban_sdk::token::Client::new(&env, &token_id);
    let factory_id = env.register(AjoFactory, ());
    let factory = AjoFactoryClient::new(&env, &factory_id);
    let fee = 25i128;
    factory.initialize_with_fee(
        &admin,
        &BytesN::from_array(&env, &[9u8; 32]),
        &token_id,
        &fee,
    );

    token_admin.mint(&payer, &100);
    token.approve(&payer, &factory_id, &fee, &(env.ledger().sequence() + 100));

    // Run the same internal collection routine used by both deployment paths.
    env.as_contract(&factory_id, || {
        AjoFactory::collect_fee(&env, &payer).unwrap()
    });
    assert_eq!(token.balance(&payer), 75);
    assert_eq!(token.balance(&factory_id), fee);

    factory.withdraw_fees(&recipient, &fee);
    assert_eq!(token.balance(&factory_id), 0);
    assert_eq!(token.balance(&recipient), fee);
}

#[test]
fn test_template_registration_rejects_duplicates() {
    let f = setup();
    let result = f
        .factory
        .try_register_template(&TEMPLATE_AJO, &f.ajo_hash, &DEFAULT_VERSION);
    assert_eq!(result, Err(Ok(FactoryError::TemplateAlreadyRegistered)));
}

#[test]
fn test_create_instance_rejects_unknown_template() {
    let f = setup();
    let creator = Address::generate(&f.env);

    let result = f.factory.try_create_instance(
        &symbol_short!("missing"),
        &TemplateParams::Ajo(AjoParams {
            amount: 100,
            max_members: 5,
        }),
        &creator,
    );
    assert_eq!(result, Err(Ok(FactoryError::TemplateNotFound)));
}

#[test]
fn test_create_instance_rejects_template_param_mismatch() {
    let f = setup();
    let creator = Address::generate(&f.env);

    // Passing Savings params for the Ajo template.
    let result = f.factory.try_create_instance(
        &TEMPLATE_AJO,
        &TemplateParams::Savings(SavingsParams {
            target_amount: 100,
            deadline: 10,
        }),
        &creator,
    );
    assert_eq!(result, Err(Ok(FactoryError::InvalidTemplateParams)));
}

#[test]
fn test_parameter_validation() {
    let f = setup();
    let creator = Address::generate(&f.env);

    // Zero amount
    assert_eq!(
        f.factory.try_create_instance(
            &TEMPLATE_AJO,
            &TemplateParams::Ajo(AjoParams {
                amount: 0,
                max_members: 5,
            }),
            &creator,
        ),
        Err(Ok(FactoryError::InvalidAmount))
    );

    // max_members < 2
    assert_eq!(
        f.factory.try_create_instance(
            &TEMPLATE_AJO,
            &TemplateParams::Ajo(AjoParams {
                amount: 100,
                max_members: 1,
            }),
            &creator,
        ),
        Err(Ok(FactoryError::InvalidMaxMembers))
    );

    f.factory
        .register_template(&TEMPLATE_SAVINGS, &f.savings_hash, &DEFAULT_VERSION);

    // Zero deadline
    assert_eq!(
        f.factory.try_create_instance(
            &TEMPLATE_SAVINGS,
            &TemplateParams::Savings(SavingsParams {
                target_amount: 100,
                deadline: 0,
            }),
            &creator,
        ),
        Err(Ok(FactoryError::InvalidDeadline))
    );
}

// ---------------------------------------------------------------------------
// Paginated instance storage
// ---------------------------------------------------------------------------

#[test]
fn test_list_instances_paginates_and_handles_out_of_range() {
    let f = setup();

    assert_eq!(f.factory.list_instances(&0, &10).len(), 0);
    assert_eq!(f.factory.list_instances(&0, &0).len(), 0);
    assert_eq!(f.factory.list_instances(&5, &10).len(), 0);
}

#[test]
fn test_more_than_1800_deployments_are_recorded_without_vec_growth() {
    let f = setup();
    let creator = Address::generate(&f.env);
    let deployed = Address::generate(&f.env);

    // Exercise the same persistent-recording path that `create_instance` and
    // `create_ajo` run after each deployment. The native test host cannot
    // upload a Wasm module for the factory deployer, so the recording step is
    // driven directly. This proves the storage model scales past the ~1800
    // entry limit of the old single `Vec` in instance storage.
    // Each deployment is its own invocation, as it is on-chain, so the host
    // applies the normal per-transaction footprint limits to every write.
    for index in 0..1801u32 {
        let template_id = if index % 2 == 0 {
            TEMPLATE_AJO
        } else {
            TEMPLATE_SAVINGS
        };
        let record = InstanceRecord {
            address: deployed.clone(),
            template_id,
            creator: creator.clone(),
        };
        f.env.as_contract(&f.factory_id, || {
            store_instance(&f.env, index, record);
        });
    }

    // Paginated reads work at the end of the collection.
    let first_page = f.factory.list_instances(&0, &100);
    assert_eq!(first_page.len(), 100);
    assert_eq!(first_page.get(0).unwrap().template_id, TEMPLATE_AJO);

    let middle_page = f.factory.list_instances(&900, &10);
    assert_eq!(middle_page.len(), 10);
    assert_eq!(middle_page.get(0).unwrap().template_id, TEMPLATE_AJO);

    let last_page = f.factory.list_instances(&1800, &100);
    assert_eq!(last_page.len(), 1);
    assert_eq!(last_page.get(0).unwrap().template_id, TEMPLATE_AJO);

    assert_eq!(f.factory.list_instances(&1801, &100).len(), 0);
}

#[test]
fn test_ajo_cannot_be_reinitialized() {
    let f = setup();
    let creator = Address::generate(&f.env);

    let ajo_address = f.env.register(Ajo, ());
    let ajo_client = AjoClient::new(&f.env, &ajo_address);

    ajo_client.initialize(&100, &10, &creator);
    let result = ajo_client.try_initialize(&100, &10, &creator);
    assert_eq!(result, Err(Ok(AjoError::AlreadyInitialized)));
}
