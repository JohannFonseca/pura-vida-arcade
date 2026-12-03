#!/usr/bin/env bash
# Compila, despliega a Testnet y muestra el contract id.
set -euo pipefail
SOURCE="${1:-agropacto-producer}"
stellar contract build
stellar contract deploy --wasm target/wasm32v1-none/release/arcade_dice.wasm --source "$SOURCE" --network testnet --alias arcade-climb
