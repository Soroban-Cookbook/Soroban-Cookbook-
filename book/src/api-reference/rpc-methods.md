# RPC Methods

Stellar RPC (formerly Soroban RPC) is a JSON-RPC 2.0 service for reading network state, simulating contracts, and submitting transactions. Send every request as an HTTPS `POST` with `Content-Type: application/json`. RPC is a gateway, not a historical indexer: it keeps a bounded recent ledger window, so use an indexer for long-term data.

Use the public **Testnet** endpoint `https://soroban-testnet.stellar.org` for development. For Mainnet, choose a provider from the official [RPC providers list](https://developers.stellar.org/docs/data/apis/rpc/providers). These examples assume `jq` is installed:

```bash
RPC=https://soroban-testnet.stellar.org
```

Every request carries `"jsonrpc": "2.0"` and a caller-chosen `"id"`, which is echoed in the response. Responses contain either `result` or `error` (with `code`, `message`, and optional `data`), so check for `error` before reading method output. Use unique IDs when sending concurrent requests.

## Health and network

`getHealth` returns `"status": "healthy"` plus the latest and oldest retained ledgers. `getLatestLedger` returns the latest `sequence`, `id`, and `protocolVersion`. `getNetwork` returns the `passphrase`, `protocolVersion`, and optional `friendbotUrl`.

```bash
curl -s -X POST "$RPC" -H 'Content-Type: application/json' -d '{
  "jsonrpc":"2.0","id":1,"method":"getHealth"
}' | jq

curl -s -X POST "$RPC" -H 'Content-Type: application/json' -d '{
  "jsonrpc":"2.0","id":2,"method":"getLatestLedger"
}' | jq

curl -s -X POST "$RPC" -H 'Content-Type: application/json' -d '{
  "jsonrpc":"2.0","id":3,"method":"getNetwork"
}' | jq
```

## Simulate, submit, and poll

`simulateTransaction` dry-runs a single-operation transaction supplied as the base64 XDR `transaction` parameter, with optional `resourceConfig`. It returns `results`, `minResourceFee`, `transactionData`, diagnostic `events`, and `error` on failure. `sendTransaction` submits a signed envelope and returns `status` (`PENDING`, `DUPLICATE`, `TRY_AGAIN_LATER`, or `ERROR`) and a transaction `hash`. `getTransaction` polls that hash for `SUCCESS`, `FAILED`, or `NOT_FOUND`, together with `resultXdr` and `resultMetaXdr`.

```bash
curl -s -X POST "$RPC" -H 'Content-Type: application/json' -d '{
  "jsonrpc":"2.0","id":4,"method":"simulateTransaction",
  "params":{"transaction":"<base64-xdr-envelope>"}
}' | jq

curl -s -X POST "$RPC" -H 'Content-Type: application/json' -d '{
  "jsonrpc":"2.0","id":5,"method":"sendTransaction",
  "params":{"transaction":"<base64-signed-xdr-envelope>"}
}' | jq

curl -s -X POST "$RPC" -H 'Content-Type: application/json' -d '{
  "jsonrpc":"2.0","id":6,"method":"getTransaction",
  "params":{"hash":"<transaction-hash>"}
}' | jq
```

Always simulate before signing so the envelope includes the returned `transactionData` and resource fee. After `sendTransaction`, poll `getTransaction` every 1–3 seconds until it reaches a terminal status.

## Ledger entries and events

`getLedgerEntries` reads live contract state by base64-encoded XDR `LedgerKey`. `getEvents` queries contract events for a `startLedger` and optional contract/topic filters, returning `events` and `latestLedger`.

```bash
curl -s -X POST "$RPC" -H 'Content-Type: application/json' -d '{
  "jsonrpc":"2.0","id":7,"method":"getLedgerEntries",
  "params":{"keys":["<base64-xdr-ledger-key>"]}
}' | jq

curl -s -X POST "$RPC" -H 'Content-Type: application/json' -d '{
  "jsonrpc":"2.0","id":8,"method":"getEvents",
  "params":{
    "startLedger":1000000,
    "filters":[{"type":"contract","contractIds":["<contract-id>"]}],
    "pagination":{"limit":100}
  }
}' | jq
```

Rust contracts use the `soroban-sdk` client instead of raw XDR; see the [Hello World example](../examples/basics/01-hello-world.md). For response details, see the official [RPC methods reference](https://developers.stellar.org/docs/data/apis/rpc/api-reference/methods).

**Next steps:** read [Transactions](../core-concepts/transactions.md), then try [Installation](../getting-started/installation.md) and [Troubleshooting](../docs/troubleshooting.md).
