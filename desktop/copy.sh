# Puts the project on this Linux's own disk and goes there. Run `npm run build` first: the pages are packed into the program.
. ~/.cargo/env
src=$(cd "$(dirname "$0")/.." && pwd); w=${ZO7AL_WORK:-/root/zcode}; out=$src/desktop/out
[ -f "$src/dist/index.html" ] || { echo "run first: npm run build"; exit 1; }
mkdir -p "$w/src" "$out"
for d in dist src-tauri tests; do rm -rf "${w:?}/src/$d"; done
cp -r "$src/dist" "$src/tests" "$src/LICENSES.txt" "$w/src/"
mkdir -p "$w/src/engine"; (cd "$src/engine" && tar c --exclude=./node_modules .) | tar x -C "$w/src/engine"
mkdir "$w/src/src-tauri"; (cd "$src/src-tauri" && tar c --exclude=./gen --exclude=./target .) | tar x -C "$w/src/src-tauri"
export CARGO_TARGET_DIR=$w/target
[ -n "$FULL" ] || export CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$w/src/src-tauri/Cargo.toml" | head -1)
# the engine as its makers publish it on npm, checked against the sum npm gives
engine() {
  local d=$w/src/engine/node_modules/@opencode/cli-$1 v=2.6.7
  [ -x "$d/bin/opencode" ] && return
  local j=$(curl -fsS "https://registry.npmjs.org/@opencode/cli-$1/$v") f=$w/cli-$1.tgz
  curl -fsSL -o "$f" "https://registry.npmjs.org/@opencode/cli-$1/-/cli-$1-$v.tgz"
  [ "$(echo "$j" | grep -o '"integrity":"sha512-[^"]*"' | head -1 | cut -d'"' -f4)" = "sha512-$(openssl dgst -sha512 -binary "$f" | base64 -w0)" ] || { echo "the engine for $1 is not the one npm lists"; exit 1; }
  mkdir -p "$d"; tar xzf "$f" -C "$d" --strip-components=1; chmod +x "$d/bin/opencode"; rm "$f"
}
cd "$w/src/src-tauri"
