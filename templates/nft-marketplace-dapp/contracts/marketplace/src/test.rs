#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Env, String};

#[test]
fn test_mint_list_and_buy() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(NFTMarketplaceContract, ());
    let client = NFTMarketplaceContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let buyer = Address::generate(&env);

    client.initialize(&admin);

    let uri = String::from_str(&env, "ipfs://bafybeicookbooknft123");
    let token_id = client.mint(&creator, &creator, &uri);
    assert_eq!(token_id, 1);

    let nft = client.get_nft(&1);
    assert_eq!(nft.owner, creator);
    assert_eq!(nft.uri, uri);

    // Creator lists NFT for 500 XLM
    client.list_item(&creator, &1, &500);
    let listing = client.get_listing(&1);
    assert_eq!(listing.seller, creator);
    assert_eq!(listing.price, 500);

    // No payment token is configured, so the NFT stays in escrow.
    assert_eq!(
        client.try_buy_item(&buyer, &1),
        Err(Ok(MarketplaceError::PaymentFailed))
    );
    let updated_nft = client.get_nft(&1);
    assert_eq!(updated_nft.owner, contract_id);
    assert_eq!(client.get_listing(&1).price, 500);
}

#[test]
fn test_cancel_listing() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(NFTMarketplaceContract, ());
    let client = NFTMarketplaceContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);

    client.initialize(&admin);

    let uri = String::from_str(&env, "ipfs://nft-cancel-test");
    let token_id = client.mint(&creator, &creator, &uri);

    client.list_item(&creator, &token_id, &1000);
    assert_eq!(client.get_listing(&token_id).price, 1000);

    client.cancel_listing(&creator, &token_id);
    let nft = client.get_nft(&token_id);
    assert_eq!(nft.owner, creator);
    assert!(client.try_get_listing(&token_id).is_err());
}

#[test]
fn test_buyer_pays_seller_on_purchase() {
    use soroban_sdk::token::{Client as TokenClient, StellarAssetClient};

    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(NFTMarketplaceContract, ());
    let client = NFTMarketplaceContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let seller = Address::generate(&env);
    let buyer = Address::generate(&env);

    let payment = env.register_stellar_asset_contract_v2(admin.clone());
    StellarAssetClient::new(&env, &payment.address()).mint(&buyer, &1_000);

    client.initialize(&admin);
    client.set_payment_token(&admin, &payment.address());

    let uri = String::from_str(&env, "ipfs://paid-nft");
    let token_id = client.mint(&seller, &seller, &uri);
    client.list_item(&seller, &token_id, &400);
    client.buy_item(&buyer, &token_id);

    let money = TokenClient::new(&env, &payment.address());
    assert_eq!(money.balance(&buyer), 600);
    assert_eq!(money.balance(&seller), 400);
    assert_eq!(client.get_nft(&token_id).owner, buyer);
}

#[test]
fn test_only_admin_sets_payment_token() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(NFTMarketplaceContract, ());
    let client = NFTMarketplaceContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let stranger = Address::generate(&env);
    client.initialize(&admin);

    assert_eq!(
        client.try_set_payment_token(&stranger, &Address::generate(&env)),
        Err(Ok(MarketplaceError::Unauthorized))
    );
}
