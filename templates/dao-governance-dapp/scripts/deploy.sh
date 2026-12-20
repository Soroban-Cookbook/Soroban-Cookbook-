#!/bin/bash
# Build and Deploy DAO Governance Contract to Stellar Testnet

set -e

for tool in stellar jq; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "❌ Required tool '$tool' is not installed or not on PATH." >&2
    exit 1
  fi
done

echo "🏛️ Building DAO Governance Smart Contract..."
cd "$(dirname "$0")/../contracts/governance"
stellar contract build

WASM_PATH="../../target/wasm32v1-none/release/dao_governance.wasm"
if [ ! -f "$WASM_PATH" ]; then
  echo "❌ WASM artifact not found at $WASM_PATH" >&2
  exit 1
fi

echo "🚀 Deploying to Stellar Testnet..."
CONTRACT_ID=$(stellar contract deploy \
  --wasm "$WASM_PATH" \
  --source deployer \
  --network testnet)

echo "✅ Contract Deployed Successfully!"
echo "Contract ID: $CONTRACT_ID"

echo "⚙️ Initializing DAO Parameters..."
DEPLOYER_ADDRESS=$(stellar keys address deployer)

stellar contract invoke \
  --id "$CONTRACT_ID" \
  --source deployer \
  --network testnet \
  -- \
  initialize \
  --admin "$DEPLOYER_ADDRESS" \
  --quorum_votes 1000 \
  --voting_period_ledgers 17280

echo "📝 Updating Frontend Configuration..."
CONFIG_FILE="../../frontend/src/app.js"
sed -i.bak "s/contractId: \".*\"/contractId: \"$CONTRACT_ID\"/" "$CONFIG_FILE" && rm -f "${CONFIG_FILE}.bak"

echo "🎉 DAO Governance Ready! Run 'cd frontend && npm run dev'."
