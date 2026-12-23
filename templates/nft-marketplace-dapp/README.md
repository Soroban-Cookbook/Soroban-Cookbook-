# Soroban NFT Marketplace dApp Template

A full-stack digital collectible and marketplace template on Stellar using Soroban smart contracts and Freighter Wallet.

---

## 🌟 Features

- **NFT Minting & Storage:** Mint NFTs with on-chain Token IDs and IPFS/Arweave URI metadata.
- **Fixed-Price Marketplace:** Secure contract escrow for listed NFTs, atomic payment settlement, and listing cancellation.
- **Modern Responsive Web Client:** Gallery grid, minting modal, price display, and buy flow.
- **Freighter Wallet Integration:** Interactive wallet connection and transaction signing.
- **Automated Deployment:** Testnet deployment script included.

---

## 📁 Project Structure

```
nft-marketplace-dapp/
├── contracts/
│   └── marketplace/
│       └── src/
│           ├── lib.rs       # NFT & Marketplace contract logic
│           └── test.rs      # Unit test suite
├── frontend/
│   ├── index.html           # Marketplace gallery UI
│   ├── package.json         # Web dependencies
│   └── src/
│       ├── app.js           # Client interactions & wallet logic
│       └── styles.css       # Dark-mode marketplace styling
├── scripts/
│   └── deploy.sh            # Automated deployment script
├── Cargo.toml               # Rust package configuration
└── README.md                # Project documentation
```

---

## 🚀 Getting Started

### 1. Test Contracts
This template is a single package that is a member of the cookbook Cargo
workspace, so it is built and tested by `cargo build --workspace` /
`cargo test --workspace`. Run it directly from the repository root:

```bash
cargo test -p nft-marketplace-dapp
```

Or from inside the template directory:

```bash
cd templates/nft-marketplace-dapp
cargo test
```

### 2. Deploy to Testnet

You need a funded identity and the address of the token buyers will pay with
(see [Payment token](#-payment-token)). For testnet XLM:

```bash
stellar keys generate deployer --network testnet
stellar keys fund deployer --network testnet
PAYMENT_TOKEN=$(stellar contract id asset --asset native --network testnet)
./scripts/deploy.sh "$PAYMENT_TOKEN"
```

The script builds the contract, deploys it, calls `initialize`, then calls
`set_payment_token`, and writes the contract and token addresses into
`frontend/src/app.js`. It exits with a readable error if the token address is
missing or malformed. Set `SOURCE=<identity>` to use an identity other than
`deployer`.

### 3. Start Frontend
```bash
cd frontend
npm install
npm run dev
```

---

## 💰 Payment token

Buyers pay in a SEP-41 token, not in a hard-coded asset. The marketplace stores
that token's address once, and `buy_item` transfers the listing price from the
buyer to the seller in it. **Until an admin sets it, every purchase fails with
`PaymentFailed`** (the NFT stays safely in escrow).

Set it up in this order:

1. **Initialize**: `initialize(admin)`. This records the admin who may configure the marketplace.
2. **Set the payment token**: `set_payment_token(admin, token)`. Admin only; pass the token contract ID (`C...`). `scripts/deploy.sh` does steps 1 and 2 for you.
3. **Mint**: `mint(creator, recipient, uri)` returns the new token ID.
4. **List**: `list_item(seller, token_id, price)` escrows the NFT. `price` is in the payment token's smallest unit.
5. **Buy**: `buy_item(buyer, token_id)`. The buyer must hold at least `price` of the payment token.

Manual invocation (replace the placeholders):

```bash
stellar contract invoke --id $CONTRACT_ID --source deployer --network testnet -- \
  set_payment_token --admin $(stellar keys address deployer) --payment_token $PAYMENT_TOKEN
```

You can call `set_payment_token` again later to switch tokens. In the web
client, a marketplace without a payment token shows a warning banner and the
Buy buttons are disabled.
