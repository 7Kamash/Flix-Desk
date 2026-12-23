#!/bin/bash
# Builds the DLLs that run inside Windows' own processes, into out/.
# Needs a llvm-mingw toolchain: LLVM_MINGW=<folder with bin/clang++.exe>.
cd "$(dirname "$0")" || exit 1
CC="${LLVM_MINGW:-/c/Program Files/Windhawk/Compiler}/bin"
mkdir -p out obj
F="-target x86_64-w64-mingw32 -O2 -DUNICODE -D_UNICODE -DWINVER=0x0A00 -D_WIN32_WINNT=0x0A00 -D_WIN32_IE=0x0A00 -DNTDDI_VERSION=0x0A000008 -D__USE_MINGW_ANSI_STDIO=0"
MH="minhook/src/buffer.c minhook/src/hook.c minhook/src/trampoline.c minhook/src/hde/hde64.c"
for f in $MH; do "$CC/clang++.exe" -x c $F -Iminhook/include -c $f -o obj/$(basename $f .c).o || exit 1; done
L="-lcomctl32 -lole32 -loleaut32 -lruntimeobject"
build() { # out id version extra-flags sources... -- libs
  out=$1 id=$2 ver=$3 extra=$4 src=$5 libs=$6
  "$CC/clang++.exe" -std=c++23 $F -DWH_MOD -DWH_MOD_ID="L\"$id\"" -DWH_MOD_VERSION="L\"$ver\"" $extra \
    -Ishim -Iminhook/include -Imods -include windhawk_api.h -shared -static -s -Wl,--no-insert-timestamp \
    $src shim/shim.cpp obj/buffer.o obj/hook.o obj/trampoline.o obj/hde64.o -o out/$out.dll $L $libs > obj/$out.log 2>&1
  echo "$out: exit $?"
}
want() { [ -z "$ONLY" ] || [[ " $ONLY " == *" $1 "* ]]; }
want gb-taskbar && build gb-taskbar taskbar-icon-size 1.3.10 "" "mods/taskbar-icon-size.cpp mods/glass.cpp" "-lshcore -lversion -lgdi32" &
want gb-notify && build gb-notify windows-11-notification-center-styler 1.7 "-DGB_NO_BEFORE_UNINIT -DGB_LATE" mods/windows-11-notification-center-styler.cpp "-lshlwapi" &
want gb-settings && build gb-settings windows-11-settings-styler 1.1 "-DGB_NO_BEFORE_UNINIT -DGB_LATE" mods/windows-11-settings-styler.cpp "" &
want gb-start && build gb-start windows-11-start-menu-styler 1.7 "-DGB_NO_BEFORE_UNINIT -DGB_LATE" mods/windows-11-start-menu-styler.cpp "-lversion" &
files() {
  (cd mods && "$CC/clang++.exe" -std=c++23 $F -shared -static -s -Wl,--no-insert-timestamp files.cpp -o ../out/gb-files.dll -lole32 -loleaut32 -lruntimeobject) > obj/gb-files.log 2>&1
  echo "gb-files: exit $?"
}
want gb-files && files &
wait
