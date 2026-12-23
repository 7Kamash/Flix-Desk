#!/bin/bash
# Builds everything and makes Flix-Desk-Setup.exe in this folder.
# Needs: Rust (msvc), Node.js, Git Bash, and llvm-mingw for native/
# (LLVM_MINGW=<its folder>). Without it the DLLs already in native/out are used.
cd "$(dirname "$0")" || exit 1
T="${CARGO_TARGET_DIR:-$PWD/target}"
CXX="${LLVM_MINGW:-/c/Program Files/Windhawk/Compiler}/bin/clang++.exe"
if [ -x "$CXX" ]; then bash native/build.sh || exit 1; fi
(cd installer && CARGO_TARGET_DIR="$T/installer" cargo build --release) & I=$!
CARGO_TARGET_DIR="$T" cargo build --release || exit 1
wait $I || exit 1
node installer/pack.js "$T/release/FlixDesk.exe" "$T/installer/release/flix-desk-setup.exe" installer/licenses Flix-Desk-Setup.exe
