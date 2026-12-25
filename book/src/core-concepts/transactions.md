# Transactions

A Stellar transaction is an envelope that carries operations, a source account, a fee, a sequence number, and signatures. For a Soroban invocation, one operation is typically `InvokeHostFunction`. It identifies the invoked contract and function, contains encoded arguments, and may include an authorization tree.

The **source account** pays the transaction fee and supplies the account sequence number. Signing for that account proves transaction-source authorization; it is separate from authorization that a contract function requests from an `Address` with `require_auth`. One transaction can contain multiple operations, though all operations in a transaction are considered together for ledger effects.

## Simulation and the Footprint

Before a network submission, clients usually call `simulateTransaction`. Simulation executes the invocation against a ledger snapshot and reports likely resource requirements and Soroban authorization entries. The transaction can then be populated with those results and signed before submission.

The **footprint** describes ledger entries that the transaction may read or write. It is not a list of every possible value in contract storage, and contract source alone does not determine it. The network validates the declared footprint, limits, and resource data before execution. Simulation helps the client select a footprint and resource budget, but it is only an estimate until execution occurs on the network.

The normal submission flow is:

1. Build and simulate the transaction.
2. Add returned authorization entries and resource data.
3. Sign the transaction and required authorization.
4. Submit it through RPC.
5. Query the transaction result until the RPC status is final.

The repository's [RPC Methods](../api-reference/rpc-methods.md) and [Local Simulation](../guides/local-simulation.md) pages show the corresponding API and command workflows.

## Resources and Fees

Soroban meters transaction work using CPU instructions and memory, and separately measures ledger reads and writes. A transaction also has limits for read and write byte counts and emitted event or return data. These constraints depend on protocol and network configuration, so this page intentionally does not quote fixed limits.

The resource fee is calculated from the metered footprint and execution budget; the source account also provides the inclusion fee. Simulation reports estimates that should be reviewed, especially for transactions with variable loops or storage access. A larger or invalid declaration can increase cost or cause the transaction to fail; do not assume unused resource budget is returned.

State such as contract instance or persistent storage can expire. Extending a ledger entry's TTL is an on-ledger maintenance operation or a contract/storage operation, not ordinary transaction execution. Review the entry's durability and the ledger sequence before extending it.

## Authorization

Transaction-source signing authorizes the envelope, while `Address::require_auth()` records a contract-side requirement for the named account or contract. For a Stellar account, the transaction must contain a valid authorization entry or signature tree covering the function context. The entry describes the principal and invocation being authorized, and it expires at a ledger boundary.

For complex calls, authorization can form a tree and cover nested contract invocations. Contract code should call `require_auth()` for the party whose assets or permissions are used. The host evaluates authorization as part of transaction execution. In unit tests, SDK `testutils` such as `mock_all_auths()` can bypass real signing for deterministic tests, but it does not replace production authorization.

## Failures and Debugging

Start by distinguishing the stage:

- **Simulation failure:** the invocation cannot execute under the proposed inputs or resources. Read the diagnostic and check arguments, auth requirements, and state assumptions.
- **Submission failure:** RPC rejected or did not accept the envelope. Check the source account, sequence number, signatures, fee, and transaction structure.
- **Execution failure:** simulation and submission may succeed while on-ledger execution returns a contract or host error. Preserve the transaction hash and inspect the exact result data; representations vary by protocol and tool.
- **Resource failure:** the footprint or budget was too small, or a ledger or event limit was exceeded. Re-simulate, verify data access, reduce unnecessary work, or split the operation.
- **Authorization failure:** a required principal is missing or does not cover the correct function and arguments.

Avoid searching only for a guessed error-code mapping. Reproduce with local or test execution, compare the actual diagnostic to the SDK and CLI version, and use the official RPC result and transaction result formats.

## Next Steps

- Review [Smart Contracts](./smart-contracts.md) for contract code and state.
- Consult the [Soroban SDK reference](../api-reference/soroban-sdk.md) for auth and test utilities.
- Read the official [Stellar transaction guide](https://developers.stellar.org/docs/learn/fundamentals/transactions) and [RPC documentation](https://developers.stellar.org/docs/data/rpc).
