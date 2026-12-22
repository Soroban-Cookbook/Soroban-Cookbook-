//! # Ajo Factory — Multi-Template Factory (Issue #95)
//!
//! Factory that supports multiple contract templates with version metadata
//! and parameter validation.  Templates are registered by the factory owner;
//! callers choose a template when deploying a new instance.
//!
//! ## Templates
//! | ID | Contract | Params |
//! |----|----------|--------|
//! `ajo`     | Rotating savings pool | `amount`, `max_members` |
//! `savings` | Goal-based savings    | `target_amount`, `deadline` |
//! `escrow`  | Two-party escrow      | `beneficiary`, `amount` |
//!
//! ## Access control
//! `initialize` authenticates the factory admin. `initialize_with_fee` also
//! configures a SEP-41 fee token and per-deployment fee. Template registration
//! requires that admin. Duplicate IDs are rejected. Instance creation
//! requires the creator to authorise and, when enabled, approve the fee token.

#![cfg_attr(target_family = "wasm", no_std)]
#![allow(deprecated)]
use ajo::AjoClient;
use soroban_sdk::xdr::ToXdr;
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, token, Address, BytesN, Env,
    Symbol, Vec,
};

// ---------------------------------------------------------------------------
// Public template-ID constants
// ---------------------------------------------------------------------------

pub const TEMPLATE_AJO: Symbol = symbol_short!("ajo");
pub const TEMPLATE_SAVINGS: Symbol = symbol_short!("savings");
pub const TEMPLATE_ESCROW: Symbol = symbol_short!("escrow");
pub const DEFAULT_VERSION: Symbol = symbol_short!("v1");

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum FactoryError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    TemplateNotFound = 4,
    TemplateAlreadyRegistered = 5,
    InvalidTemplateParams = 6,
    InvalidAmount = 7,
    InvalidMaxMembers = 8,
    InvalidDeadline = 9,
    InvalidDeployFee = 10,
}

// ---------------------------------------------------------------------------
// Storage keys
// ---------------------------------------------------------------------------

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FactoryDataKey {
    WasmHash,
    Admin,
    DeployedAjos,
    /// Template metadata keyed by template ID symbol.
    Template(Symbol),
    /// Ordered list of registered template IDs.
    TemplateIds,
    /// All deployed instances (across all templates).
    ///
    /// Deprecated: kept only so existing stored keys keep their encoding.
    /// Deployments are now stored one entry per index (see `Instance(u32)`).
    Instances,
    FeeToken,
    DeployFee,
    /// Number of deployed instances recorded so far (append index).
    DeploymentCount,
    /// Individual deployed instance record stored in persistent storage.
    Instance(u32),
}

// ---------------------------------------------------------------------------
// Data types
// ---------------------------------------------------------------------------

/// Metadata stored for each registered template.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TemplateMetadata {
    pub template_id: Symbol,
    pub wasm_hash: BytesN<32>,
    pub version: Symbol,
}

/// Record of a deployed instance.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstanceRecord {
    pub address: Address,
    pub template_id: Symbol,
    pub creator: Address,
}

// ---------------------------------------------------------------------------
// Per-template constructor parameters
// ---------------------------------------------------------------------------

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AjoParams {
    pub amount: i128,
    pub max_members: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SavingsParams {
    pub target_amount: i128,
    pub deadline: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EscrowParams {
    pub beneficiary: Address,
    pub amount: i128,
}

/// Discriminated union of all supported parameter sets.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TemplateParams {
    Ajo(AjoParams),
    Savings(SavingsParams),
    Escrow(EscrowParams),
}

// ---------------------------------------------------------------------------
// Salt helper
// ---------------------------------------------------------------------------

#[contracttype]
#[derive(Clone)]
enum DeploySalt {
    Instance(Address, u32),
    /// Separate variant for the legacy `create_ajo` path to avoid salt
    /// collisions with `create_instance`.
    Ajo(Address, u32),
}

// ---------------------------------------------------------------------------
// Contract
// ---------------------------------------------------------------------------

#[contract]
pub struct AjoFactory;

#[contractimpl]
impl AjoFactory {
    /// Initialise the factory with the default Ajo WASM hash.
    ///
    /// Automatically registers the `ajo` template so existing callers that
    /// only use `create_ajo` continue to work without calling
    /// `register_template` first.
    pub fn initialize(env: Env, admin: Address, wasm_hash: BytesN<32>) -> Result<(), FactoryError> {
        if env.storage().instance().has(&FactoryDataKey::WasmHash) {
            return Err(FactoryError::AlreadyInitialized);
        }
        Self::initialize_with_config(env, admin, wasm_hash, None, 0)
    }

    /// Initialize the factory with a token and amount charged for each deploy.
    pub fn initialize_with_fee(
        env: Env,
        admin: Address,
        wasm_hash: BytesN<32>,
        fee_token: Address,
        deploy_fee: i128,
    ) -> Result<(), FactoryError> {
        if env.storage().instance().has(&FactoryDataKey::WasmHash) {
            return Err(FactoryError::AlreadyInitialized);
        }
        if deploy_fee <= 0 {
            return Err(FactoryError::InvalidDeployFee);
        }
        Self::initialize_with_config(env, admin, wasm_hash, Some(fee_token), deploy_fee)
    }

    fn initialize_with_config(
        env: Env,
        admin: Address,
        wasm_hash: BytesN<32>,
        fee_token: Option<Address>,
        deploy_fee: i128,
    ) -> Result<(), FactoryError> {
        admin.require_auth();
        env.storage().instance().set(&FactoryDataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&FactoryDataKey::WasmHash, &wasm_hash);
        if let Some(fee_token) = fee_token {
            env.storage()
                .instance()
                .set(&FactoryDataKey::FeeToken, &fee_token);
        }
        env.storage()
            .instance()
            .set(&FactoryDataKey::DeployFee, &deploy_fee);

        // Deployments are stored individually in persistent storage; the
        // counter is the next append index.
        env.storage()
            .instance()
            .set(&FactoryDataKey::DeploymentCount, &0u32);

        // Register the default Ajo template.
        let mut ids: Vec<Symbol> = Vec::new(&env);
        ids.push_back(TEMPLATE_AJO);
        env.storage()
            .instance()
            .set(&FactoryDataKey::TemplateIds, &ids);

        let meta = TemplateMetadata {
            template_id: TEMPLATE_AJO,
            wasm_hash,
            version: DEFAULT_VERSION,
        };
        env.storage()
            .instance()
            .set(&FactoryDataKey::Template(TEMPLATE_AJO), &meta);

        Ok(())
    }

    fn collect_fee(env: &Env, payer: &Address) -> Result<(), FactoryError> {
        let fee: i128 = env
            .storage()
            .instance()
            .get(&FactoryDataKey::DeployFee)
            .unwrap_or(0);
        if fee == 0 {
            return Ok(());
        }
        let fee_token: Address = env
            .storage()
            .instance()
            .get(&FactoryDataKey::FeeToken)
            .ok_or(FactoryError::NotInitialized)?;
        let factory = env.current_contract_address();
        token::Client::new(env, &fee_token).transfer_from(&factory, payer, &factory, &fee);
        env.events()
            .publish((symbol_short!("fee_paid"), payer.clone()), fee);
        Ok(())
    }

    /// Withdraw factory-held fee tokens to `recipient`. Only the admin may withdraw.
    pub fn withdraw_fees(env: Env, recipient: Address, amount: i128) -> Result<(), FactoryError> {
        if amount <= 0 {
            return Err(FactoryError::InvalidAmount);
        }
        let admin: Address = env
            .storage()
            .instance()
            .get(&FactoryDataKey::Admin)
            .ok_or(FactoryError::NotInitialized)?;
        admin.require_auth();
        let fee_token: Address = env
            .storage()
            .instance()
            .get(&FactoryDataKey::FeeToken)
            .ok_or(FactoryError::NotInitialized)?;
        token::Client::new(&env, &fee_token).transfer(
            &env.current_contract_address(),
            &recipient,
            &amount,
        );
        env.events()
            .publish((symbol_short!("fees_out"), recipient), amount);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Template registry
    // -----------------------------------------------------------------------

    /// Register a new template. Duplicate IDs are rejected. Only the factory admin.
    pub fn register_template(
        env: Env,
        template_id: Symbol,
        wasm_hash: BytesN<32>,
        version: Symbol,
    ) -> Result<(), FactoryError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&FactoryDataKey::Admin)
            .ok_or(FactoryError::NotInitialized)?;
        admin.require_auth();

        let key = FactoryDataKey::Template(template_id.clone());
        if env.storage().instance().has(&key) {
            return Err(FactoryError::TemplateAlreadyRegistered);
        }

        let meta = TemplateMetadata {
            template_id: template_id.clone(),
            wasm_hash,
            version,
        };
        env.storage().instance().set(&key, &meta);

        let mut ids: Vec<Symbol> = env
            .storage()
            .instance()
            .get(&FactoryDataKey::TemplateIds)
            .unwrap_or(Vec::new(&env));
        ids.push_back(template_id.clone());
        env.storage()
            .instance()
            .set(&FactoryDataKey::TemplateIds, &ids);

        env.events()
            .publish((symbol_short!("tmpl_reg"), template_id), ());
        Ok(())
    }

    /// Return metadata for a registered template.
    pub fn get_template(env: Env, template_id: Symbol) -> TemplateMetadata {
        env.storage()
            .instance()
            .get(&FactoryDataKey::Template(template_id))
            .expect("template not found")
    }

    /// Return all registered template IDs.
    pub fn get_template_ids(env: Env) -> Vec<Symbol> {
        env.storage()
            .instance()
            .get(&FactoryDataKey::TemplateIds)
            .unwrap_or(Vec::new(&env))
    }

    // -----------------------------------------------------------------------
    // Instance creation
    // -----------------------------------------------------------------------

    /// Deploy a new instance of any registered template.
    ///
    /// `params` must match the chosen `template_id`; a mismatch returns
    /// `InvalidTemplateParams`.  Per-template business rules (e.g. positive
    /// amounts) are validated before deployment.
    #[allow(deprecated)]
    pub fn create_instance(
        env: Env,
        template_id: Symbol,
        params: TemplateParams,
        creator: Address,
    ) -> Result<Address, FactoryError> {
        creator.require_auth();

        let meta: TemplateMetadata = env
            .storage()
            .instance()
            .get(&FactoryDataKey::Template(template_id.clone()))
            .ok_or(FactoryError::TemplateNotFound)?;

        // Validate params match the template and satisfy business rules.
        match (&template_id, &params) {
            (id, TemplateParams::Ajo(p)) if *id == TEMPLATE_AJO => {
                if p.amount <= 0 {
                    return Err(FactoryError::InvalidAmount);
                }
                if p.max_members < 2 {
                    return Err(FactoryError::InvalidMaxMembers);
                }
            }
            (id, TemplateParams::Savings(p)) if *id == TEMPLATE_SAVINGS => {
                if p.target_amount <= 0 {
                    return Err(FactoryError::InvalidAmount);
                }
                if p.deadline == 0 {
                    return Err(FactoryError::InvalidDeadline);
                }
            }
            (id, TemplateParams::Escrow(p)) if *id == TEMPLATE_ESCROW => {
                if p.amount <= 0 {
                    return Err(FactoryError::InvalidAmount);
                }
            }
            _ => return Err(FactoryError::InvalidTemplateParams),
        }

        Self::collect_fee(&env, &creator)?;

        let index = deployment_count(&env);
        let salt_preimage = DeploySalt::Instance(creator.clone(), index);
        let salt = env.crypto().sha256(&salt_preimage.to_xdr(&env));

        let deployed_address = env
            .deployer()
            .with_current_contract(salt)
            .deploy(meta.wasm_hash);

        // Initialise the deployed contract for Ajo templates.
        if template_id == TEMPLATE_AJO {
            if let TemplateParams::Ajo(ref p) = params {
                let ajo_client = AjoClient::new(&env, &deployed_address);
                ajo_client.initialize(&p.amount, &p.max_members, &creator);
            }
        }

        let record = InstanceRecord {
            address: deployed_address.clone(),
            template_id: template_id.clone(),
            creator: creator.clone(),
        };
        store_instance(&env, index, record);

        env.events().publish(
            (
                symbol_short!("Created"),
                template_id,
                deployed_address.clone(),
            ),
            creator,
        );

        Ok(deployed_address)
    }

    /// Convenience wrapper — deploy an Ajo instance (backward-compatible).
    #[allow(deprecated)]
    pub fn create_ajo(
        env: Env,
        amount: i128,
        max_members: u32,
        creator: Address,
    ) -> Result<Address, FactoryError> {
        creator.require_auth();
        if amount <= 0 {
            return Err(FactoryError::InvalidAmount);
        }
        if max_members < 2 {
            return Err(FactoryError::InvalidMaxMembers);
        }

        let wasm_hash: BytesN<32> = env
            .storage()
            .instance()
            .get(&FactoryDataKey::WasmHash)
            .ok_or(FactoryError::NotInitialized)?;

        Self::collect_fee(&env, &creator)?;

        let index = deployment_count(&env);
        let salt_preimage = DeploySalt::Ajo(creator.clone(), index);
        let salt = env.crypto().sha256(&salt_preimage.to_xdr(&env));

        let deployed_address = env.deployer().with_current_contract(salt).deploy(wasm_hash);

        let ajo_client = AjoClient::new(&env, &deployed_address);
        ajo_client.initialize(&amount, &max_members, &creator);

        let record = InstanceRecord {
            address: deployed_address.clone(),
            template_id: TEMPLATE_AJO,
            creator: creator.clone(),
        };
        store_instance(&env, index, record);

        env.events().publish(
            (symbol_short!("Created"), deployed_address.clone()),
            creator,
        );

        Ok(deployed_address)
    }

    // -----------------------------------------------------------------------
    // Queries
    // -----------------------------------------------------------------------

    /// All deployed Ajo addresses (legacy).
    ///
    /// Reads from the indexed persistent deployment records. New callers
    /// should use [`list_instances`](Self::list_instances) to page results.
    pub fn get_deployed_ajos(env: Env) -> Vec<Address> {
        let total = deployment_count(&env);
        let records = Self::list_instances(env.clone(), 0, total);
        let mut ajos = Vec::new(&env);
        for record in records.iter() {
            if record.template_id == TEMPLATE_AJO {
                ajos.push_back(record.address);
            }
        }
        ajos
    }

    /// All deployed instances across all templates (legacy).
    ///
    /// Reads from the indexed persistent deployment records. New callers
    /// should use [`list_instances`](Self::list_instances) to page results.
    pub fn get_deployed_instances(env: Env) -> Vec<InstanceRecord> {
        let total = deployment_count(&env);
        Self::list_instances(env, 0, total)
    }

    /// Return a paginated slice of deployed instances.
    ///
    /// `offset` is the zero-based start index and `limit` is the maximum number
    /// of records to return. An offset past the end or a zero limit yields an
    /// empty `Vec`. Instances are stored one persistent entry per index, so
    /// this reads only the requested page.
    pub fn list_instances(env: Env, offset: u32, limit: u32) -> Vec<InstanceRecord> {
        let mut out = Vec::new(&env);
        if limit == 0 {
            return out;
        }
        let total = deployment_count(&env);
        if offset >= total {
            return out;
        }
        let end = offset.saturating_add(limit).min(total);
        let mut index = offset;
        while index < end {
            if let Some(record) = env
                .storage()
                .persistent()
                .get::<_, InstanceRecord>(&FactoryDataKey::Instance(index))
            {
                out.push_back(record);
            }
            index = index.saturating_add(1);
        }
        out
    }
}

// Bounded TTL values for individual persistent deployment records.
const INSTANCE_TTL_THRESHOLD: u32 = 17_280;
const INSTANCE_TTL_EXTEND: u32 = 120_960;

/// Read the next append index from instance storage.
fn deployment_count(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&FactoryDataKey::DeploymentCount)
        .unwrap_or(0)
}

/// Write one deployment record to persistent storage and advance the counter.
fn store_instance(env: &Env, index: u32, record: InstanceRecord) {
    let key = FactoryDataKey::Instance(index);
    env.storage().persistent().set(&key, &record);
    env.storage()
        .persistent()
        .extend_ttl(&key, INSTANCE_TTL_THRESHOLD, INSTANCE_TTL_EXTEND);
    env.storage()
        .instance()
        .set(&FactoryDataKey::DeploymentCount, &index.saturating_add(1));
}

// Re-export the template contract for WASM upload in tests.
pub use ajo::{Ajo, AjoError};

#[cfg(test)]
mod test;
