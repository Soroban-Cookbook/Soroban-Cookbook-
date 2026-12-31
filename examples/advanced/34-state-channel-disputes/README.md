# State Channel Disputes

State channel dispute resolution with challenges, responses, timeouts, and fraud proofs.

## Role in Learning Path

This is the **third step** in the [state channels learning path](../README.md#state-channels--payment-channels). After learning state channels and payment channels, this example adds:
- Formal dispute resolution mechanisms
- Challenge-response cycles
- Fraud proof generation and validation
- Timeout-based finality

**Prerequisites:** 
- Start with [`07-state-channels`](../07-state-channels/) for the foundation
- Then [`08-payment-channels`](../08-payment-channels/) for payment-specific logic

**Next step:**
- **[`13-virtual-channel`](../13-virtual-channel/)** — Route through intermediaries using these foundations

## Key Concepts

- Challenge-response dispute protocol
- Fraud proof validation
- Timelock-based settlement
- Multi-round dispute resolution
- Evidence collection and presentation

## Pattern Progression

**Generic state channels → Payment-specific → Dispute resolution → Virtual routing**

See the [advanced examples README](../README.md) for the full state channels learning path.

## Running the tests

```bash
cargo test -p state-channel-disputes
```

The tests cover channel opening validation, dispute opening and response authorization and deadlines, fraud-proof submission and slashing, finalization timing, and the full dispute lifecycle.
