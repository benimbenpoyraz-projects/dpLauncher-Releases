#!/bin/bash
set -euo pipefail

APP_NAME="dpLauncher v7"
BIN_NAME="dpLauncher"
BUNDLE_ID="com.dplauncher.app"
VERSION="7.0.0"

echo "============================================================"
echo "  dpLauncher v7 (Rust Edition) â€” macOS .app & .dmg Builder"
echo "============================================================"

# 1. Ensure Rust is installed
if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust not found â€” installing rustup..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  source "$HOME/.cargo/env"
fi

# 2. Build optimized Universal native Rust binary (Apple Silicon arm64 + Intel x86_64)
echo "[1/4] Building Universal Rust release binary (arm64 + x86_64)..."
rustup target add x86_64-apple-darwin aarch64-apple-darwin >/dev/null 2>&1 || true
cargo build --release --target x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin

mkdir -p target/universal
lipo -create \
  "target/x86_64-apple-darwin/release/${BIN_NAME}" \
  "target/aarch64-apple-darwin/release/${BIN_NAME}" \
  -output "target/universal/${BIN_NAME}"
lipo -info "target/universal/${BIN_NAME}"

# 3. Generate native macOS .icns icon from assets/logo.png
echo "[2/4] Generating AppIcon.icns..."
ICONSET_DIR="target/AppIcon.iconset"
rm -rf "$ICONSET_DIR"
mkdir -p "$ICONSET_DIR"
for sz in 16 32 128 256 512; do
  sips -z $sz $sz assets/logo.png --out "$ICONSET_DIR/icon_${sz}x${sz}.png" >/dev/null
  sips -z $((sz*2)) $((sz*2)) assets/logo.png --out "$ICONSET_DIR/icon_${sz}x${sz}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET_DIR" -o "target/AppIcon.icns"

# 4. Assemble native macOS .app bundle
echo "[3/4] Creating ${APP_NAME}.app bundle..."
DIST_DIR="target/macos_dist"
APP_BUNDLE="${DIST_DIR}/${APP_NAME}.app"
rm -rf "$DIST_DIR"
mkdir -p "${APP_BUNDLE}/Contents/MacOS" "${APP_BUNDLE}/Contents/Resources"

cp "target/universal/${BIN_NAME}" "${APP_BUNDLE}/Contents/MacOS/${BIN_NAME}"
chmod +x "${APP_BUNDLE}/Contents/MacOS/${BIN_NAME}"
cp "target/AppIcon.icns" "${APP_BUNDLE}/Contents/Resources/AppIcon.icns"

cat > "${APP_BUNDLE}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>${APP_NAME}</string>
  <key>CFBundleDisplayName</key>
  <string>${APP_NAME}</string>
  <key>CFBundleIdentifier</key>
  <string>${BUNDLE_ID}</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleExecutable</key>
  <string>${BIN_NAME}</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>LSMinimumSystemVersion</key>
  <string>12.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSMicrophoneUsageDescription</key>
  <string>dpLauncher uses your microphone for in-game Proximity Voice Chat.</string>
</dict>
</plist>
EOF

# Ad-hoc sign so macOS Gatekeeper lets it run cleanly locally
codesign --force --deep --sign - "${APP_BUNDLE}" 2>/dev/null || true

# 5. Create styled drag-to-Applications .dmg installer in ~/Downloads
echo "[4/4] Packaging styled dpLauncher_v7_macOS.dmg..."
ln -s /Applications "${DIST_DIR}/Applications"

# Prepare Retina background image (matching dpLauncher logo gradient + curved arrow)
mkdir -p "${DIST_DIR}/.background"
if [ ! -f "assets/dmg_bg.tiff" ] && [ -f "assets/gen_dmg_bg.swift" ]; then
  swift assets/gen_dmg_bg.swift target/dmg_bg_1x.png target/dmg_bg_2x.png
  tiffutil -cathidpicheck target/dmg_bg_1x.png target/dmg_bg_2x.png -out assets/dmg_bg.tiff
fi
cp "assets/dmg_bg.tiff" "${DIST_DIR}/.background/background.tiff"
cp "target/AppIcon.icns" "${DIST_DIR}/.VolumeIcon.icns"

OUT_DMG="$HOME/Downloads/dpLauncher_v7_macOS_Universal.dmg"
RW_DMG="target/dpLauncher_v7_rw.dmg"
rm -f "$RW_DMG" "$OUT_DMG"

# Detach any previously mounted volume with the same name
if [ -d "/Volumes/${APP_NAME}" ]; then
  hdiutil detach "/Volumes/${APP_NAME}" -force >/dev/null 2>&1 || true
fi

# Create read-write HFS+ DMG so Finder can store exact icon layout & background
hdiutil create -volname "${APP_NAME}" -srcfolder "${DIST_DIR}" -ov -format UDRW -fs HFS+ "$RW_DMG" >/dev/null

ATTACH_OUT=$(hdiutil attach -readwrite -noverify -noautoopen "$RW_DMG")
DEVICE=$(echo "$ATTACH_OUT" | awk '/\/Volumes\// {print $1; exit}')
MOUNT_DIR=$(echo "$ATTACH_OUT" | awk -F'\t' '/\/Volumes\// {print $3; exit}')

# Enable custom volume icon & hide internal folders
if command -v SetFile >/dev/null 2>&1; then
  SetFile -a C "$MOUNT_DIR" 2>/dev/null || true
  SetFile -a V "$MOUNT_DIR/.background" 2>/dev/null || true
fi

# Style the Finder installer window: logo-gradient background, curved arrow, big centered icons
osascript <<EOF || echo "Warning: Finder DMG styling skipped (headless environment)"
tell application "Finder"
  tell disk "${APP_NAME}"
    open
    set current view of container window to icon view
    set toolbar visible of container window to false
    set statusbar visible of container window to false
    set the bounds of container window to {200, 120, 860, 548}
    set viewOptions to the icon view options of container window
    set arrangement of viewOptions to not arranged
    set icon size of viewOptions to 128
    set text size of viewOptions to 14
    set background picture of viewOptions to file ".background:background.tiff"
    set position of item "${APP_NAME}.app" of container window to {165, 195}
    set position of item "Applications" of container window to {495, 195}
    update without registering applications
    delay 2
    close
    open
    delay 1
    close
  end tell
end tell
EOF

sync
sleep 1
hdiutil detach "$DEVICE" >/dev/null 2>&1 || hdiutil detach "$DEVICE" -force >/dev/null 2>&1 || true

# Compress into final read-only UDZO DMG
hdiutil convert "$RW_DMG" -format UDZO -imagekey zlib-level=9 -o "$OUT_DMG" >/dev/null
rm -f "$RW_DMG"

echo ""
echo "============================================================"
echo "  SUCCESS! macOS Installer created:"
echo "  $OUT_DMG"
echo "============================================================"
