# RPC Methods

The Soroban RPC exposes a JSON-RPC 2.0 interface. All methods are called via HTTP POST to the RPC endpoint (e.g., `https://soroban-testnet.stellar.org`).

---

## Endpoints

| Network | RPC URL |
|---------|---------|
| Testnet | `https://soroban-testnet.stellar.org` |
| Mainnet | `https://soroban-rpc.stellar.org` |

---

## simulateTransaction

Dry-runs a transaction and returns the resource consumption, authorization entries, and return value — without submitting to the network. Always simulate before submitting to get accurate resource fees and footprint.

**Request**

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "simulateTransaction",
  "params": {
    "transaction": "<base64-encoded XDR transaction envelope>"
  }
}
```

**Response fields**

| Field | Type | Description |
|-------|------|-------------|
| `results` | array | Return value and auth entries for each operation. |
| `cost` | object | `cpuInsns` and `memBytes` consumed. |
| `minResourceFee` | string | Minimum resource fee in stroops. |
| `latestLedger` | number | Ledger number at time of simulation. |
| `error` | string | Present only on failure; human-readable reason. |

---

## sendTransaction

Submits a signed transaction to the network. Returns immediately with a status of `PENDING`; poll `getTransaction` for the final result.

**Request**

```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "method": "sendTransaction",
  "params": {
    "transaction": "<base64-encoded signed XDR envelope>"
  }
}
```

**Response fields**

| Field | Type | Description |
|-------|------|-------------|
| `hash` | string | Transaction hash (hex). |
| `status` | string | `PENDING`, `DUPLICATE`, `TRY_AGAIN_LATER`, or `ERROR`. |
| `latestLedger` | number | Current ledger sequence. |
| `latestLedgerCloseTime` | string | Unix timestamp of the latest closed ledger. |

A status of `PENDING` means the transaction was accepted; poll `getTransaction` to confirm finality.

---

## getTransaction

Returns the status and result of a previously submitted transaction.

**Request**

```json
{
  "jsonrpc": "2.0",
  "id": 3,
  "method": "getTransaction",
  "params": {
    "hash": "<transaction-hash>"
  }
}
```

**Response fields**

| Field | Type | Description |
|-------|------|-------------|
| `status` | string | `SUCCESS`, `FAILED`, or `NOT_FOUND`. |
| `resultXdr` | string | Base64 XDR of the transaction result (on `SUCCESS` or `FAILED`). |
| `resultMetaXdr` | string | Base64 XDR of transaction meta (ledger changes). |
| `ledger` | number | Ledger in which the transaction was included. |
| `createdAt` | string | Unix timestamp when the ledger closed. |

Poll this method every 1–3 seconds until `status` is `SUCCESS` or `FAILED`.

---

## getLedgerEntries

Fetches one or more raw ledger entries by their XDR keys. Useful for reading contract storage directly without invoking the contract.

**Request**

```json
{
  "jsonrpc": "2.0",
  "id": 4,
  "method": "getLedgerEntries",
  "params": {
    "keys": ["<base64-encoded XDR LedgerKey>", "..."]
  }
}
```

**Response fields**

| Field | Type | Description |
|-------|------|-------------|
| `entries` | array | Each entry has `key`, `xdr`, and `lastModifiedLedgerSeq`. |
| `latestLedger` | number | Current ledger sequence. |

---

## getLatestLedger

Returns the latest ledger sequence and hash. Use this to check network liveness or to anchor a simulation to a specific ledger.

**Request**

```json
{
  "jsonrpc": "2.0",
  "id": 5,
  "method": "getLatestLedger",
  "params": {}
}
```

**Response fields**

| Field | Type | Description |
|-------|------|-------------|
| `id` | string | Hash of the latest ledger. |
| `sequence` | number | Sequence number of the latest ledger. |
| `protocolVersion` | number | Current protocol version. |

---

## getEvents

Queries contract events emitted in a ledger range. Events are indexed by contract ID, topic filters, and ledger sequence.

**Request**

```json
{
  "jsonrpc": "2.0",
  "id": 6,
  "method": "getEvents",
  "params": {
    "startLedger": 1000000,
    "filters": [
      {
        "type": "contract",
        "contractIds": ["<contract-id>"],
        "topics": [["<topic-XDR>"]]
      }
    ],
    "pagination": { "limit": 100 }
  }
}
```

**Response fields**

| Field | Type | Description |
|-------|------|-------------|
| `events` | array | Each event has `type`, `ledger`, `contractId`, `id`, `topic`, `value`. |
| `latestLedger` | number | Latest ledger at query time. |

---

## Further Reading

- [Soroban RPC OpenRPC spec](https://developers.stellar.org/network/soroban-rpc/api-reference)
- [Transactions](../core-concepts/transactions.md) — how transactions are structured before submission
- [JavaScript SDK](https://stellar.github.io/js-stellar-sdk/) — client library that wraps these RPC calls
