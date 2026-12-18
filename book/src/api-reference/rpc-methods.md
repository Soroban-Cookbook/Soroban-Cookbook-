# Soroban RPC API Reference

The Soroban RPC API provides endpoints for submitting transactions, querying contract state, and monitoring the network. This guide documents the most commonly-used RPC methods.

For complete API documentation, see the [official Soroban RPC documentation](https://developers.stellar.org/docs/learn/storing-data).

## Overview

The Soroban RPC provides:
- **Transaction Submission** – submit and track transactions
- **Contract Invocation** – call contract methods and read state
- **Event Queries** – retrieve emitted events for indexing
- **Account Information** – query account details and balances

---

## Most Used RPC Methods

### 1. `getLatestLedger()`

Returns information about the most recent ledger.

**Use Case:** Get current ledger sequence, timestamp, and other metadata for contract operations.

```bash
curl -X POST https://soroban-rpc.stellar.org \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "getLatestLedger",
    "params": []
  }'
```

**Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "sequence": 50000000,
    "protocolVersion": 21,
    "timestamp": "1703001600"
  }
}
```

**Common uses:**
- Determine timeout values for transaction submission
- Get current timestamp for time-sensitive operations
- Check network status

---

### 2. `sendTransaction()`

Submit a signed transaction to the network for processing.

**Use Case:** Deploy contracts, invoke contract functions, and perform state mutations.

```bash
curl -X POST https://soroban-rpc.stellar.org \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "sendTransaction",
    "params": {
      "transaction": "AAAAAgAAAABz4...[signed XDR]"
    }
  }'
```

**Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "id": "0123456789abcdef...",
    "status": "PENDING",
    "latestLedger": 50000000,
    "latestLedgerCloseTime": "1703001600"
  }
}
```

**Usage:**
1. Create a Soroban transaction using `soroban-js` or `soroban-cli`
2. Sign the transaction with private keys
3. Encode as XDR (binary format)
4. Submit to RPC endpoint

**Example with JavaScript:**
```javascript
const { SorobanRpc } = require('@stellar/js-stellar-sdk');

const rpc = new SorobanRpc.Server('https://soroban-rpc.stellar.org');

// Build and sign transaction
const signedTx = /* ... */;

// Submit
const result = await rpc.sendTransaction(signedTx);
console.log('Transaction ID:', result.id);
console.log('Status:', result.status);
```

---

### 3. `getTransaction()`

Query the status and result of a submitted transaction.

**Use Case:** Poll transaction status until it's confirmed or finalized.

```bash
curl -X POST https://soroban-rpc.stellar.org \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "getTransaction",
    "params": {
      "hash": "0123456789abcdef..."
    }
  }'
```

**Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "status": "SUCCESS",
    "latestLedger": 50000005,
    "latestLedgerCloseTime": "1703001610",
    "oldestLedger": 50000000,
    "oldestLedgerCloseTime": "1703001600",
    "applicationOrder": 1,
    "envelopeXdr": "AAAAAgAAAABz4...",
    "resultXdr": "AAAAAAAAAGQAAAAAAAAAAA=="
  }
}
```

**Status values:**
- `PENDING` – transaction submitted, waiting to be included
- `SUCCESS` – transaction included and succeeded
- `FAILED` – transaction failed during execution
- `NOT_FOUND` – transaction hash not found

**Example polling pattern:**
```javascript
async function waitForTransaction(hash) {
  for (let i = 0; i < 60; i++) {
    const result = await rpc.getTransaction(hash);
    if (result.status !== 'PENDING') {
      return result;
    }
    await new Promise(r => setTimeout(r, 1000)); // Wait 1 second
  }
  throw new Error('Transaction timeout');
}
```

---

### 4. `simulateTransaction()`

Simulate a transaction to preview its effects without actually submitting it.

**Use Case:** Estimate fees, validate parameters, and preview contract execution results before committing.

```bash
curl -X POST https://soroban-rpc.stellar.org \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "simulateTransaction",
    "params": {
      "transaction": "AAAAAgAAAABz4...[unsigned XDR]"
    }
  }'
```

**Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "error": null,
    "transactionData": "...",
    "events": [
      {
        "type": "contract",
        "ledger": 50000000,
        "ledgerCloseTime": 1703001600,
        "contractId": "...",
        "id": "0000000268435456-0000000000",
        "pagingToken": "0000000268435456-0000000000",
        "topic": ["...", "..."],
        "value": {
          "type": "u64",
          "value": "1000"
        },
        "inSuccessfulContractInvocation": true
      }
    ],
    "minFee": "100",
    "latestLedger": 50000000,
    "latestLedgerCloseTime": "1703001600"
  }
}
```

**Returns:**
- `minFee` – minimum fee required for the transaction
- `events` – contract events that would be emitted
- `transactionData` – encoded result data
- `error` – validation errors if any

**Example usage:**
```javascript
// Preview a contract invocation before submitting
const simulationResult = await rpc.simulateTransaction(unsignedTx);

if (simulationResult.error) {
  console.error('Simulation error:', simulationResult.error);
  return;
}

console.log('Estimated fee:', simulationResult.minFee);
console.log('Events emitted:', simulationResult.events.length);
```

---

### 5. `getEvents()`

Query contract events for off-chain indexing and monitoring.

**Use Case:** Track token transfers, state changes, and other contract activities for applications and indexers.

```bash
curl -X POST https://soroban-rpc.stellar.org \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "getEvents",
    "params": {
      "startLedger": 49999900,
      "filters": [
        {
          "type": "contract",
          "contractIds": ["CABC..."],
          "topics": [["AAAADwAAAAV0cmFuc2Zlcg=="]]
        }
      ],
      "pagination": {
        "limit": 100,
        "cursor": null
      }
    }
  }'
```

**Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "events": [
      {
        "type": "contract",
        "ledger": 50000000,
        "ledgerCloseTime": 1703001600,
        "contractId": "CABC...",
        "id": "0000000268435456-0000000000",
        "pagingToken": "0000000268435456-0000000000",
        "topic": [
          "AAAADwAAAAV0cmFuc2Zlcg==",
          "GDZSTWYG3GXPQX62Q3V3B2RPKH3FGVDAWPBKIMZHGW63NVJFH4GG4UX7",
          "GCEZWJG63SCJNLHT4DKX5820YKTZWS7YRZWD5H527CZRIEKJ4IXW6DPO"
        ],
        "value": {
          "type": "i128",
          "value": "1000000"
        },
        "inSuccessfulContractInvocation": true
      }
    ],
    "latestLedger": 50000000
  }
}
```

**Common parameters:**
- `startLedger` – ledger to start searching from
- `filters` – filter by contract ID or topics
- `pagination.limit` – max events per request
- `pagination.cursor` – continue from previous query

**Usage for indexing:**
```javascript
async function indexContractEvents(contractId, startLedger) {
  let cursor = null;
  let currentLedger = startLedger;

  while (true) {
    const result = await rpc.getEvents({
      startLedger: currentLedger,
      filters: [{
        type: 'contract',
        contractIds: [contractId],
      }],
      pagination: {
        limit: 100,
        cursor: cursor,
      }
    });

    // Process events
    for (const event of result.events) {
      await processEvent(event);
    }

    // Stop if no more events
    if (result.events.length < 100) {
      break;
    }

    cursor = result.events[result.events.length - 1].pagingToken;
  }
}
```

---

## Commonly Used Endpoints

### Testnet
```
https://soroban-testnet-rpc.stellar.org
```

### Mainnet
```
https://soroban-rpc.stellar.org
```

---

## Error Handling

RPC methods return standardized JSON-RPC error responses:

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "error": {
    "code": -32600,
    "message": "Invalid Request",
    "data": "..."
  }
}
```

**Common error codes:**
- `-32600` – Invalid Request
- `-32601` – Method not found
- `-32603` – Internal error
- `-32000` – Server error

**Example error handling:**
```javascript
try {
  const result = await rpc.getTransaction(hash);
  if (result.status === 'FAILED') {
    console.error('Transaction failed');
  }
} catch (error) {
  if (error.response?.error?.code === -32000) {
    console.error('RPC server error:', error.message);
  } else {
    console.error('Network error:', error.message);
  }
}
```

---

## JavaScript SDK Example

Using `@stellar/js-stellar-sdk`:

```javascript
const StellarSDK = require('@stellar/js-stellar-sdk');
const { SorobanRpc, nativeToScVal, Address } = StellarSDK;

const rpc = new SorobanRpc.Server('https://soroban-testnet-rpc.stellar.org');

async function invokeContract() {
  // 1. Get latest ledger
  const ledger = await rpc.getLatestLedger();
  console.log('Latest ledger:', ledger.sequence);

  // 2. Build transaction
  // (see deployment guide for details)

  // 3. Simulate to get fee and validate
  const simResult = await rpc.simulateTransaction(unsignedTx);
  if (simResult.error) {
    throw new Error(simResult.error);
  }

  // 4. Sign and submit
  const signedTx = /* ... sign with keypair */;
  const submitResult = await rpc.sendTransaction(signedTx);
  console.log('Transaction ID:', submitResult.id);

  // 5. Wait for result
  let result = await rpc.getTransaction(submitResult.id);
  while (result.status === 'PENDING') {
    await new Promise(r => setTimeout(r, 1000));
    result = await rpc.getTransaction(submitResult.id);
  }

  console.log('Final status:', result.status);
  return result;
}
```

---

## Best Practices

1. **Use `simulateTransaction()` before `sendTransaction()`** – Always preview effects and fees
2. **Implement exponential backoff** – When polling `getTransaction()`, use increasingly longer delays
3. **Handle PENDING status gracefully** – Transactions can take 5-10 seconds to finalize
4. **Filter events by contract ID** – `getEvents()` without filters returns all events (expensive)
5. **Set reasonable timeout values** – RPC operations can be slow; allow 30+ seconds for confirmations
6. **Batch event queries** – Use pagination to retrieve large event sets efficiently

---

## Related Documentation

- [Official Soroban RPC Docs](https://developers.stellar.org/docs/learn/storing-data)
- [Deployment Guide](../guides/deployment.md)
- [Testing Guide](../guides/testing.md)
- [JavaScript SDK Reference](https://developers.stellar.org/docs/learn/stellar-smart-contracts/learning/storing-data)

