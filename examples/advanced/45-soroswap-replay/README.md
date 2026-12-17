# How a Soroswap trade changes the next quote

If a trader swaps 5 XLM for USDC and immediately asks for the same trade again,
will the second quote match the first?

[The test](tests/swap.rs) runs the Soroswap router and XLM/USDC pair from
[Mainnet ledger 66,042,116](https://horizon.stellar.org/ledgers/66042116).
[Kanatoko](https://crates.io/crates/kanatoko) loads their Wasm and ledger
entries from a local snapshot. All writes stay in memory.

## Run the example

From this directory, fetch the locked dependencies once, then run offline.

```sh
cargo fetch --locked
cargo test --locked --offline
```

This example has its own Cargo workspace. It runs on the host and requires
no wallet, RPC URL or Wasm build.

## Follow the balances

The trader is a local account with 100 XLM and a USDC trustline. Authorization
is mocked so the example can focus on how the router settles a trade.

| Step | Result |
| --- | --- |
| Quote 5 XLM | 0.5846285 USDC |
| Swap with that minimum | The trader receives 0.5846285 USDC |
| Read the reserves | The pair gains 5 XLM and loses 0.5846285 USDC |
| Quote another 5 XLM | 0.5840221 USDC |

Both assets use seven decimal places. For example, the router returns
`5_846_285` for the first output. The test checks the trader's balance and
both reserves independently of the return value.

The pool now holds more XLM and less USDC. The second quote uses these new
reserves. Reusing the first minimum would ask for more USDC than the second
quote offers. Running the test again starts with the original reserves.

## Snapshot

[The fixture](fixtures/xlm-usdc-66042116.json) contains the state used by
this trade, including the deployed [Soroswap contracts](https://github.com/soroswap/core)
([Apache-2.0](fixtures/LICENSE-APACHE)).
Its provenance records the network, ledger hash and protocol version.
To explore other trade sizes, adjust the input and the expected outputs
together. A different route can require entries outside this snapshot.
