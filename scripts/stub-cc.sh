#!/bin/sh
# Stand-in C compiler for type-checking the iOS build on Linux, where Apple's SDK
# isn't available. It writes empty object files, so the result can't run; it only
# lets Cargo get past dependencies that compile small C files. Real builds happen
# on macOS (Codemagic).
#
#   CC_aarch64_apple_ios=$PWD/scripts/stub-cc.sh AR_aarch64_apple_ios=ar SDKROOT=/tmp \
#     cargo build --release --target aarch64-apple-ios --lib
out=""
prev=""
for a in "$@"; do
  case "$prev" in -o) out="$a" ;; esac
  case "$a" in -o?*) out="${a#-o}" ;; -Fo?*) out="${a#-Fo}" ;; esac
  prev="$a"
done
[ -n "$out" ] && : > "$out"
exit 0
