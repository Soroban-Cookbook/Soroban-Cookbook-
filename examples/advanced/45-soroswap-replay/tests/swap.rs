//! Run a Soroswap trade locally and compare two quotes for the same input.
use kanatoko::mainnet;
use kanatoko::soroban_sdk::{token, vec, Vec};

const XLM: &str = "CAS3J7GYLGXMF6TDJBBYYSE3HQ6BBSMLNUQ34T6TZMYMW2EVH34XOWMA";
const USDC: &str = "CCW67TSZV3SSS2HXMBQ5JFGCKJNXKZM7UQUWUZPUTHXSTZLEO7SJMI75";
const ROUTER: &str = "CAG5LRYQ5JVEUI5TEID72EYOVX44TTUJT5BQR2J6J77FH65PCCFAJDDH";
const PAIR: &str = "CAM7DY53G63XA4AJRS24Z6VFYAFSSF76C3RZ45BE5YU3FQS5255OOABP";
const FIVE_XLM: i128 = 50_000_000;

#[test]
fn the_next_five_xlm_buy_less_usdc() {
    mainnet()
        .cache("fixtures/xlm-usdc-66042116.json")
        .offline()
        .run(|fork| {
            let env = fork.env();
            let xlm = fork.contract(XLM);
            let usdc = fork.contract(USDC);
            let router = fork.contract(ROUTER);
            let pair = fork.contract(PAIR);

            // The trader exists only in this test. Allow it to receive USDC.
            fork.mock_all_auths();
            let trader = fork.local_account("book-user");
            fork.fund_local_account(&trader, 1_000_000_000);
            fork.invoke::<()>(&usdc, "trust", (trader.clone(),));
            fork.invoke::<()>(&usdc, "set_authorized", (trader.clone(), true));

            let path = vec![env, xlm, usdc.clone()];
            let quote = || {
                let amounts: Vec<i128> =
                    fork.invoke(&router, "router_get_amounts_out", (FIVE_XLM, path.clone()));
                amounts.last().unwrap()
            };
            let reserves = || fork.invoke::<(i128, i128)>(&pair, "get_reserves", ());
            let balance = || token::Client::new(env, &usdc).balance(&trader);

            let (xlm_before, usdc_before) = reserves();
            let balance_before = balance();
            let minimum = quote();
            assert_eq!(minimum, 5_846_285);

            // Require the quoted output and set a deadline five minutes ahead.
            let deadline = env.ledger().timestamp() + 300;
            let amounts: Vec<i128> = fork.invoke(
                &router,
                "swap_exact_tokens_for_tokens",
                (FIVE_XLM, minimum, path.clone(), trader.clone(), deadline),
            );
            let received = amounts.last().unwrap();
            assert_eq!(received, minimum);
            assert_eq!(balance() - balance_before, received);

            // The pair lists XLM first. This swap changes the next quote.
            let (xlm_after, usdc_after) = reserves();
            assert_eq!(xlm_after - xlm_before, FIVE_XLM);
            assert_eq!(usdc_before - usdc_after, received);
            assert_eq!(quote(), 5_840_221);
        })
        .unwrap();
}
