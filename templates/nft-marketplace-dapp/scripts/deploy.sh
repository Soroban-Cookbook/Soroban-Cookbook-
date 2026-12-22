#!/bin/bash
# Build and deploy the NFT Marketplace contract to Stellar Testnet.
#
# Usage: ./scripts/deploy.sh <payment-token-address>
#
# <payment-token-address> is the SEP-41 token contract (for example the testnet
# XLM Stellar Asset Contract) that buyers pay with. The marketplace rejects
# every purchase until it is set, so this script sets it right after initialize.

set -euo pipefail

usage() {
  cat <<'USAGE' >&2
Usage: ./scripts/deploy.sh <payment-token-address>

  <payment-token-address>  Contract ID (C...) of the token buyers pay with.
                           Example: stellar contract id asset --asset native --network testnet

Environment:
  SOURCE   Stellar CLI identity to deploy and administer with (default: deployer)
USAGE
}

PAYMENT_TOKEN="${1:-}"
if [ -z "$PAYMENT_TOKEN" ]; then
  echo "error: missing payment token address." >&2
  echo "buy_item fails with PaymentFailed until the admin calls set_payment_token." >&2
  usage
  exit 1
fi
if ! [[ "$PAYMENT_TOKEN" =~ ^C[A-Z2-7]{55}$ ]]; then
  echo "error: '$PAYMENT_TOKEN' is not a valid contract address (expected C followed by 55 base32 characters)." >&2
  usage
  exit 1
fi

SOURCE="${SOURCE:-deployer}"

echo "🎨 Building NFT Marketplace Smart Contract..."
cd "$(dirname "$0")/../contracts/marketplace"
cargo build --target wasm32-unknown-unknown --release

WASM_PATH="../../target/wasm32-unknown-unknown/release/nft_marketplace.wasm"

echo "🚀 Deploying to Stellar Testnet..."
CONTRACT_ID=$(stellar contract deploy \
  --wasm "$WASM_PATH" \
  --source "$SOURCE" \
  --network testnet)

echo "✅ Contract Deployed Successfully!"
echo "Contract ID: $CONTRACT_ID"

echo "⚙️ Initializing Marketplace..."
ADMIN_ADDRESS=$(stellar keys address "$SOURCE")

stellar contract invoke \
  --id "$CONTRACT_ID" \
  --source "$SOURCE" \
  --network testnet \
  -- \
  initialize \
  --admin "$ADMIN_ADDRESS"

echo "💰 Setting payment token to $PAYMENT_TOKEN..."
stellar contract invoke \
  --id "$CONTRACT_ID" \
  --source "$SOURCE" \
  --network testnet \
  -- \
  set_payment_token \
  --admin "$ADMIN_ADDRESS" \
  --payment_token "$PAYMENT_TOKEN"

echo "📝 Updating Frontend Configuration..."
CONFIG_FILE="../../frontend/src/app.js"
sed -i.bak "s/contractId: \".*\"/contractId: \"$CONTRACT_ID\"/" "$CONFIG_FILE" && rm -f "${CONFIG_FILE}.bak"
sed -i.bak "s/paymentToken: \".*\"/paymentToken: \"$PAYMENT_TOKEN\"/" "$CONFIG_FILE" && rm -f "${CONFIG_FILE}.bak"

echo "🎉 NFT Marketplace Ready! Run 'cd frontend && npm run dev'."
