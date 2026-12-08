#!/usr/bin/env bash
set -euo pipefail
NETWORK="${NETWORK:-testnet}"
SOURCE="${SOURCE:-default}"
cd "$(dirname "$0")/.."
stellar contract build
WASM=$(find . -name "pulse.wasm" | head -1)
echo "Deploying $WASM..."
CONTRACT_ID=$(stellar contract deploy --wasm "$WASM" --source "$SOURCE" --network "$NETWORK")
echo "Contract ID: $CONTRACT_ID"
