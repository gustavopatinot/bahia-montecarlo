#!/usr/bin/env bash
set -euo pipefail

OS_NAME="$(uname -s)"
ARCH_NAME="$(uname -m)"

echo "⚓ Empaquetando Depot de Steam para Bahía Montecarlo (${OS_NAME} ${ARCH_NAME})..."
cargo test --release
cargo build --release

if [ "${OS_NAME}" = "Darwin" ]; then
  DEPOT_DIR="dist/steam_depot_macos_${ARCH_NAME}"
  APP_BUNDLE="${DEPOT_DIR}/BahiaMontecarlo.app/Contents"
  mkdir -p "${APP_BUNDLE}/MacOS"
  cp target/release/bahia_desktop "${APP_BUNDLE}/MacOS/BahiaMontecarlo"
  cp target/release/bahia_server "${DEPOT_DIR}/bahia_montecarlo_mesa_web"
  cp steam_appid.txt "${DEPOT_DIR}/"
  cat > "${APP_BUNDLE}/Info.plist" << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key>
  <string>BahiaMontecarlo</string>
  <key>CFBundleIdentifier</key>
  <string>com.brujuladeazar.bahiamontecarlo</string>
  <key>CFBundleName</key>
  <string>Bahía Montecarlo</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>0.1.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF
  chmod +x "${APP_BUNDLE}/MacOS/BahiaMontecarlo" "${DEPOT_DIR}/bahia_montecarlo_mesa_web"
else
  DEPOT_DIR="dist/steam_depot_linux_${ARCH_NAME}"
  mkdir -p "${DEPOT_DIR}"
  cp target/release/bahia_desktop "${DEPOT_DIR}/bahia_montecarlo"
  cp target/release/bahia_server "${DEPOT_DIR}/bahia_montecarlo_mesa_web"
  cp steam_appid.txt "${DEPOT_DIR}/"
  chmod +x "${DEPOT_DIR}/bahia_montecarlo" "${DEPOT_DIR}/bahia_montecarlo_mesa_web"
fi

ls -lh "${DEPOT_DIR}"
echo "✅ Depot listo para SteamPipe en ${DEPOT_DIR}"
