#!/usr/bin/env bash
set -euo pipefail

echo "⚓ Empaquetando Depot de Steam para Bahía Montecarlo (Linux x86_64 / Steam Deck)..."
cargo test --release
cargo build --release

DEPOT_DIR="dist/steam_depot_linux_x64"
mkdir -p "${DEPOT_DIR}"
cp target/release/bahia_desktop "${DEPOT_DIR}/bahia_montecarlo"
cp target/release/bahia_server "${DEPOT_DIR}/bahia_montecarlo_mesa_web"
cp steam_appid.txt "${DEPOT_DIR}/"

chmod +x "${DEPOT_DIR}/bahia_montecarlo" "${DEPOT_DIR}/bahia_montecarlo_mesa_web"
ls -lh "${DEPOT_DIR}"
echo "✅ Depot listo para SteamPipe en ${DEPOT_DIR}"
