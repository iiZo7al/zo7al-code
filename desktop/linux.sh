#!/bin/bash
# Builds the Linux app: an AppImage that runs as it is, and a .deb for Ubuntu and Debian. FULL=1 for the one to give out; `linux.sh test` only runs the tests.
set -eo pipefail
. "$(dirname "$0")/copy.sh"
engine linux-x64
if [ "$1" = test ]; then 
  # the engine carries a JavaScript runtime, which stands in for node here; the key store is a throwaway one
  mkdir -p "$w/bin" "$w/keys"; printf '#!/bin/sh\nBUN_BE_BUN=1 exec "%s" "$@"\n' "$w/src/engine/node_modules/@opencode/cli-linux-x64/bin/opencode" > "$w/bin/node"; chmod +x "$w/bin/node"
  export PATH="$w/bin:$PATH" XDG_DATA_HOME="$w/keys"
  exec dbus-run-session -- bash -c 'printf test | gnome-keyring-daemon --unlock --components=secrets >/dev/null; cargo test --lib'
fi
# with the updater's key in TAURI_SIGNING_PRIVATE_KEY the AppImage also gets the signature that updates need
upd=false; [ -z "$TAURI_SIGNING_PRIVATE_KEY" ] || upd=true
# NO_STRIP: its strip is too old for new libraries, and it would cut the engine's own code out of the engine
NO_STRIP=1 APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build --bundles deb,appimage --config "{\"build\":{\"beforeBuildCommand\":\"\"},\"bundle\":{\"createUpdaterArtifacts\":$upd}}"
b=$CARGO_TARGET_DIR/release/bundle
cp "$b"/appimage/*_"$version"_amd64.AppImage "$out/Zo7al-Code-Linux-$version.AppImage"
cp "$b"/deb/*_"$version"_amd64.deb "$out/Zo7al-Code-Linux-$version.deb"
for s in "$b"/appimage/*_"$version"_amd64.AppImage.sig; do [ -f "$s" ] && $upd && cp "$s" "$out/Zo7al-Code-Linux-$version.AppImage.sig"; done
ls -la "$out"
