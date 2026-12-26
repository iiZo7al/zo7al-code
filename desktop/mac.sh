#!/bin/bash
# Builds the Mac app on Linux with the SDK of the owner's own Xcode (the one xtool unpacked): one app for each chip, signed without an Apple account.
# `mac.sh check` stops after compiling for Apple's chip.
set -eo pipefail
. "$(dirname "$0")/copy.sh"
d=$HOME/.swiftpm/swift-sdks/darwin.artifactbundle; export MACOSX_DEPLOYMENT_TARGET=11.0
sdk=$d/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk; export SDKROOT=$sdk
rt=$(ls $d/Developer/Toolchains/XcodeDefault.xctoolchain/usr/lib/clang/*/lib/darwin/libclang_rt.osx.a | head -1)
for chip in aarch64 x86_64; do
  t=$chip-apple-darwin; u=${t//-/_}; c="--target=$([ $chip = aarch64 ] && echo arm64 || echo x86_64)-apple-macos11.0 -isysroot $sdk"
  export CC_$u=/opt/swift/usr/bin/clang CXX_$u=/opt/swift/usr/bin/clang++ AR_$u=/opt/swift/usr/bin/llvm-ar CFLAGS_$u="$c" CXXFLAGS_$u="$c"
  up=$(echo $u | tr a-z A-Z); f="-Clink-arg=-fuse-ld=lld -Clink-arg=-B$d/toolset/bin -Clink-arg=$rt"
  for a in $c; do f+=" -Clink-arg=$a"; done
  export CARGO_TARGET_${up}_LINKER=/opt/swift/usr/bin/clang CARGO_TARGET_${up}_RUSTFLAGS="$f"
  if [ "$1" = check ]; then cargo check --release --lib --target $t; exit; fi
  n=$([ $chip = aarch64 ] && echo arm64 || echo x64); engine darwin-$n
  cargo build --release --locked --bin zo7al-code --target $t --features tauri/custom-protocol
  a="$w/mac-$chip/Zo7al Code.app"; rm -rf "$w/mac-$chip"; mkdir -p "$a/Contents/MacOS" "$a/Contents/Resources/engine"
  cp "$CARGO_TARGET_DIR/$t/release/zo7al-code" "$a/Contents/MacOS/"
  # the engine keeps the signature its makers gave it
  cp "$w/src/engine/node_modules/@opencode/cli-darwin-$n/bin/opencode" "$a/Contents/Resources/engine/engine"
  cp icons/icon.icns "$w/src/LICENSES.txt" "$a/Contents/Resources/"
  sed "s/@VERSION@/$version/g" "$src/desktop/Info.plist" > "$a/Contents/Info.plist"; printf 'APPL????' > "$a/Contents/PkgInfo"
  rcodesign sign --code-signature-flags runtime --entitlements-xml-file "$src/desktop/entitlements.plist" "$a"
  n=$([ $chip = aarch64 ] && echo Apple-Silicon || echo Intel); z=$out/Zo7al-Code-Mac-$n-$version.zip; rm -f "$z"
  (cd "$w/mac-$chip" && zip -qry "$z" "Zo7al Code.app")
  # what a Mac that already has the app updates from
  tar -C "$w/mac-$chip" -czf "$out/Zo7al-Code-Mac-$n-$version.app.tar.gz" "Zo7al Code.app"
done
ls -la "$out"
