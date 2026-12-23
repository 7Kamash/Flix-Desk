// Flix Desk engine: the parts of WindhawkUtils the mods use. GPL-3.0.
#pragma once
#include <windhawk_api.h>
#include <commctrl.h>
#include <initializer_list>
#include <memory>
#include <string>
#include <string_view>
#include <type_traits>
#include <vector>

namespace WindhawkUtils {

struct SYMBOL_HOOK {
    std::vector<std::wstring> symbols;
    void** originalFunction = nullptr;
    void* hookFunction = nullptr;
    bool optional = false;

    SYMBOL_HOOK() = default;

    template <typename Prototype>
    SYMBOL_HOOK(std::initializer_list<std::wstring_view> names,
                Prototype** original,
                std::type_identity_t<Prototype*> hook = nullptr,
                bool optional = false)
        : symbols(names.begin(), names.end()),
          originalFunction(reinterpret_cast<void**>(original)),
          hookFunction(reinterpret_cast<void*>(hook)),
          optional(optional) {}
};

// The offsets come from a file FlixDesk.exe prepares per Windows build (see
// src/symbols.rs), so no symbol engine runs inside explorer.
bool HookSymbols(HMODULE module, const SYMBOL_HOOK* hooks, size_t count,
                 const WH_HOOK_SYMBOLS_OPTIONS* options = nullptr);

template <typename Prototype>
BOOL SetFunctionHook(Prototype* target, Prototype* hook, Prototype** original) {
    return Wh_SetFunctionHook(reinterpret_cast<void*>(target),
                              reinterpret_cast<void*>(hook),
                              reinterpret_cast<void**>(original));
}

using WH_SUBCLASSPROC = LRESULT(CALLBACK*)(HWND, UINT, WPARAM, LPARAM, DWORD_PTR);
BOOL SetWindowSubclassFromAnyThread(HWND hWnd, WH_SUBCLASSPROC proc, DWORD_PTR refData);
void RemoveWindowSubclassFromAnyThread(HWND hWnd, WH_SUBCLASSPROC proc);

}  // namespace WindhawkUtils
