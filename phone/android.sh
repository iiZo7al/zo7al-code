#!/bin/bash
# Builds the Android app (Git Bash on Windows). One file for every phone, signed with the key in keys/.
set -eo pipefail
cd "$(dirname "$0")"; . D:/zo7al-build/env.sh; export PATH="/d/zo7al-build/jdk21/bin:$PATH" CARGO_TARGET_DIR=${ZCODE_TARGET:-C:/zcode-build/target-android}
export CC_armv7_linux_androideabi=$B/armv7a-linux-androideabi28-clang.cmd AR_armv7_linux_androideabi=$B/llvm-ar.exe CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER=$B/armv7a-linux-androideabi28-clang.cmd
# the app goes out to everyone, so the folders of the PC it was built on are not written into it
root=$(cygpath -w "$PWD"); home=$(cygpath -w "$USERPROFILE"); mkdir -p src-tauri/.cargo
printf "[target.'cfg(target_os = \"android\")']\nrustflags = ['--remap-path-prefix=%s=home', '--remap-path-prefix=%s=cargo', '--remap-path-prefix=%s=zo7al-code']\n" "$home" "$home\\.cargo" "$root" > src-tauri/.cargo/config.toml
v=$(sed -n 's/^version = "\(.*\)"/\1/p' src-tauri/Cargo.toml | head -1)
../node_modules/.bin/tauri android build --apk --target aarch64 armv7 x86_64 --ci
mkdir -p out; cp src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk "out/Zo7al-Code-Android-$v.apk"; ls -la out
