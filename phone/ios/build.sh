#!/bin/bash
# Builds the iPhone and iPad app inside the Linux that holds xtool. The .ipa is unsigned: whoever installs it signs it with their own Apple account.
set -eo pipefail
. /etc/profile.d/zo7al.sh
src=$(cd "$(dirname "$0")/.." && pwd); w=/root/zcode; a=$w/phone-app; mkdir -p $w/phone-lib $w/phone $a "$src/out"
export CARGO_TARGET_DIR=$w/phone-target IPHONEOS_DEPLOYMENT_TARGET=16.0
sdk=$(find ~/.swiftpm/swift-sdks/darwin.artifactbundle/Developer -maxdepth 6 -name iPhoneOS.sdk | head -1)
[ -n "$sdk" ] || { echo "no iPhone SDK"; exit 1; }
export SDKROOT=$sdk; cc="--target=arm64-apple-ios16.0 -isysroot $sdk"
export CC_aarch64_apple_ios=/opt/swift/usr/bin/clang CXX_aarch64_apple_ios=/opt/swift/usr/bin/clang++ AR_aarch64_apple_ios=/opt/swift/usr/bin/llvm-ar
export CFLAGS_aarch64_apple_ios="$cc" CXXFLAGS_aarch64_apple_ios="$cc" CARGO_PROFILE_RELEASE_LTO=off
# the page is put into the program while it is compiled, so it has to lie beside it; it comes fresh from the desktop app
rm -rf $w/phone/src-tauri $w/phone/ui; mkdir -p $w/phone/ui; cp "$src/../src-tauri/src/remote.html" $w/phone/ui/index.html
(cd "$src" && tar c --exclude=gen/android --exclude=src-tauri/target src-tauri) | tar x -C $w/phone
cd $w/phone/src-tauri
cargo rustc --release --locked --lib --target aarch64-apple-ios --features tauri/custom-protocol --crate-type staticlib
cp $CARGO_TARGET_DIR/aarch64-apple-ios/release/libzo7al_code_phone_lib.a $w/phone-lib/
crate() { cargo metadata --format-version 1 --locked --filter-platform aarch64-apple-ios | grep -o "\"manifest_path\":\"[^\"]*/$1-[0-9][^\"/]*/Cargo.toml\"" | head -1 | cut -d'"' -f4 | xargs dirname; }
rm -rf $a/Sources; cp -r "$src/ios/." $a/
cp -r "$(crate tauri)/mobile/ios-api/Sources/Tauri" $a/Sources/
cp -r "$(crate tauri-plugin-barcode-scanner)/ios/Sources" $a/Sources/tauri-plugin-barcode-scanner
cp "$src/src-tauri/icons/icon.png" $a/AppIcon.png
cd $a; xtool dev build -c release --ipa
v=$(sed -n 's/^version = "\(.*\)"/\1/p' "$src/src-tauri/Cargo.toml" | head -1); cp xtool/Zo7alCode.ipa "$src/out/Zo7al-Code-iPhone-$v.ipa"; ls -la "$src/out"
