// Flix Desk engine: loads one module's settings, hooks and symbols, and runs its
// life cycle inside the Windows process it was put in. GPL-3.0.
#include <windhawk_api.h>
#include <windhawk_utils.h>

#include <atomic>
#include <cstdarg>
#include <cstdio>
#include <map>
#include <mutex>
#include <string>
#include <unordered_map>

#include "../minhook/include/MinHook.h"
extern "C" {
#include "../minhook/src/hde/hde64.h"
}

bool g_gbLog;

namespace {

HMODULE g_self;
std::wstring g_dir;  // the engine folder, with a trailing backslash
HANDLE g_logFile = INVALID_HANDLE_VALUE;
std::mutex g_configMutex, g_valuesMutex, g_logMutex, g_commandMutex;
std::unordered_map<std::wstring, std::wstring> g_config;
std::map<std::wstring, std::string> g_values;
std::atomic<bool> g_running, g_leaving;
std::atomic<int> g_inside;  // calls from outside that haven't returned
HANDLE g_startThread;

std::wstring Utf8(const char* text, size_t length) {
    int size = MultiByteToWideChar(CP_UTF8, 0, text, (int)length, nullptr, 0);
    std::wstring wide(size, L'\0');
    MultiByteToWideChar(CP_UTF8, 0, text, (int)length, wide.data(), size);
    return wide;
}

bool ReadFileText(const std::wstring& path, std::string& text) {
    HANDLE file = CreateFileW(path.c_str(), GENERIC_READ,
                              FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                              nullptr, OPEN_EXISTING, 0, nullptr);
    if (file == INVALID_HANDLE_VALUE) {
        return false;
    }
    char buffer[8192];
    DWORD read = 0;
    while (ReadFile(file, buffer, sizeof(buffer), &read, nullptr) && read) {
        text.append(buffer, read);
    }
    CloseHandle(file);
    return true;
}

// One `key=value` per line, UTF-8. Keys never hold '=', values may.
bool LoadConfig() {
    std::string text;
    if (!ReadFileText(g_dir + L"config\\" WH_MOD_ID L".cfg", text)) {
        return false;
    }
    std::unordered_map<std::wstring, std::wstring> config;
    size_t start = 0;
    while (start < text.size()) {
        size_t end = text.find('\n', start);
        if (end == std::string::npos) {
            end = text.size();
        }
        size_t length = end - start;
        if (length && text[start + length - 1] == '\r') {
            length--;
        }
        size_t equals = text.find('=', start);
        if (equals != std::string::npos && equals < start + length) {
            config[Utf8(text.data() + start, equals - start)] =
                Utf8(text.data() + equals + 1, start + length - equals - 1);
        }
        start = end + 1;
    }
    std::lock_guard lock(g_configMutex);
    g_config = std::move(config);
    g_gbLog = g_config[L"__log"] == L"1";
    return true;
}

std::wstring ConfigValue(PCWSTR format, va_list args) {
    WCHAR key[512];
    if (_vsnwprintf_s(key, ARRAYSIZE(key), _TRUNCATE, format, args) < 0) {
        return {};
    }
    std::lock_guard lock(g_configMutex);
    auto it = g_config.find(key);
    return it == g_config.end() ? std::wstring() : it->second;
}

// The identity of the module's PDB, which names its offsets file.
std::wstring PdbIdentity(HMODULE module) {
    auto base = (const BYTE*)module;
    auto nt = (const IMAGE_NT_HEADERS*)(base + ((const IMAGE_DOS_HEADER*)base)->e_lfanew);
    const auto& directory = nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_DEBUG];
    auto entry = (const IMAGE_DEBUG_DIRECTORY*)(base + directory.VirtualAddress);
    for (DWORD i = 0; i < directory.Size / sizeof(*entry); i++) {
        if (entry[i].Type != IMAGE_DEBUG_TYPE_CODEVIEW || !entry[i].AddressOfRawData) {
            continue;
        }
        struct CodeView {
            DWORD signature;
            GUID guid;
            DWORD age;
        };
        auto info = (const CodeView*)(base + entry[i].AddressOfRawData);
        if (info->signature != 'SDSR') {
            continue;
        }
        WCHAR name[64];
        const GUID& g = info->guid;
        swprintf_s(name, L"%08X%04X%04X%02X%02X%02X%02X%02X%02X%02X%02X%X", (unsigned)g.Data1,
                   g.Data2, g.Data3, g.Data4[0], g.Data4[1], g.Data4[2], g.Data4[3], g.Data4[4],
                   g.Data4[5], g.Data4[6], g.Data4[7], (unsigned)info->age);
        return name;
    }
    return {};
}

}  // namespace

// Read from outside with ReadProcessMemory: 0 starting, 1 on, 2 failed, 3 off.
extern "C" __declspec(dllexport) volatile LONG GB_Status = 0;

void GbLog(PCWSTR format, ...) {
    WCHAR text[2048];
    va_list args;
    va_start(args, format);
    int length = _vsnwprintf_s(text, ARRAYSIZE(text) - 2, _TRUNCATE, format, args);
    va_end(args);
    if (length < 0) {
        length = (int)wcslen(text);
    }
    text[length++] = L'\n';
    text[length] = 0;
    char utf8[6144];
    int size = WideCharToMultiByte(CP_UTF8, 0, text, length, utf8, sizeof(utf8), nullptr, nullptr);
    std::lock_guard lock(g_logMutex);
    if (g_logFile == INVALID_HANDLE_VALUE) {
        WCHAR path[MAX_PATH];
        swprintf_s(path, L"%slogs\\" WH_MOD_ID L"-%u.log", g_dir.c_str(), GetCurrentProcessId());
        g_logFile = CreateFileW(path, FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_DELETE,
                                nullptr, OPEN_ALWAYS, 0, nullptr);
    }
    if (g_logFile != INVALID_HANDLE_VALUE) {
        DWORD written;
        WriteFile(g_logFile, utf8, size, &written, nullptr);
    }
}

int Wh_GetIntSetting(PCWSTR valueName, ...) {
    va_list args;
    va_start(args, valueName);
    std::wstring value = ConfigValue(valueName, args);
    va_end(args);
    return _wtoi(value.c_str());
}

PCWSTR Wh_GetStringSetting(PCWSTR valueName, ...) {
    va_list args;
    va_start(args, valueName);
    std::wstring value = ConfigValue(valueName, args);
    va_end(args);
    auto copy = new WCHAR[value.size() + 1];
    memcpy(copy, value.c_str(), (value.size() + 1) * sizeof(WCHAR));
    return copy;
}

void Wh_FreeStringSetting(PCWSTR string) {
    delete[] string;
}

int Wh_GetIntValue(PCWSTR valueName, int defaultValue) {
    int value;
    return Wh_GetBinaryValue(valueName, &value, sizeof(value)) == sizeof(value) ? value
                                                                               : defaultValue;
}

BOOL Wh_SetIntValue(PCWSTR valueName, int value) {
    return Wh_SetBinaryValue(valueName, &value, sizeof(value));
}

size_t Wh_GetBinaryValue(PCWSTR valueName, void* buffer, size_t bufferSize) {
    // -1 is the mods' own switch for "send no usage stats".
    if (wcscmp(valueName, L"statsTimerLastTime") == 0) {
        memset(buffer, 0xFF, bufferSize);
        return bufferSize;
    }
    std::lock_guard lock(g_valuesMutex);
    auto it = g_values.find(valueName);
    if (it == g_values.end() || it->second.size() > bufferSize) {
        return 0;
    }
    memcpy(buffer, it->second.data(), it->second.size());
    return it->second.size();
}

BOOL Wh_SetBinaryValue(PCWSTR valueName, const void* buffer, size_t bufferSize) {
    std::lock_guard lock(g_valuesMutex);
    g_values[valueName].assign((const char*)buffer, bufferSize);
    return TRUE;
}

size_t Wh_GetModStoragePath(PWSTR, size_t) {
    return 0;
}

const WH_URL_CONTENT* Wh_GetUrlContent(PCWSTR, const WH_GET_URL_CONTENT_OPTIONS*) {
    return nullptr;
}

void Wh_FreeUrlContent(const WH_URL_CONTENT*) {}

BOOL Wh_SetFunctionHook(void* target, void* hook, void** original) {
    void* trampoline = nullptr;
    MH_STATUS status = MH_CreateHook(target, hook, &trampoline);
    if (status == MH_OK) {
        if (original) {
            *original = trampoline;
        }
        status = MH_QueueEnableHook(target);
    }
    if (status != MH_OK) {
        Wh_Log(L"Hook at %p failed: %S", target, MH_StatusToString(status));
        return FALSE;
    }
    return TRUE;
}

BOOL Wh_ApplyHookOperations() {
    return MH_ApplyQueued() == MH_OK;
}

// The mods only look for a load of a double from [rcx+offset] and for the end
// of the function, so that is all that gets a text.
BOOL Wh_Disasm(void* address, WH_DISASM_RESULT* result) {
    hde64s hs;
    unsigned length = hde64_disasm(address, &hs);
    if (!length || (hs.flags & F_ERROR)) {
        return FALSE;
    }
    result->length = length;
    strcpy_s(result->text, "?");
    if (hs.opcode == 0xC3) {
        strcpy_s(result->text, "ret");
    } else if (hs.p_rep == 0xF2 && hs.opcode == 0x0F && hs.opcode2 == 0x10 && hs.modrm_rm == 1 &&
               !hs.rex_b && (hs.modrm_mod == 1 || hs.modrm_mod == 2)) {
        unsigned offset = hs.modrm_mod == 1 ? hs.disp.disp8 : hs.disp.disp32;
        sprintf_s(result->text, "movsd xmm%d, qword ptr [rcx+0x%x]",
                  hs.modrm_reg + (hs.rex_r ? 8 : 0), offset);
    }
    return TRUE;
}

// Modules that are off at first have a list of names of their own.
#ifndef GB_SYMBOLS
#define GB_SYMBOLS
#endif

namespace WindhawkUtils {

bool HookSymbols(HMODULE module, const SYMBOL_HOOK* hooks, size_t count,
                 const WH_HOOK_SYMBOLS_OPTIONS*) {
    std::wstring identity = PdbIdentity(module);
    std::string text;
    if (identity.empty() || !ReadFileText(g_dir + L"symbols\\" GB_SYMBOLS + identity + L".txt", text)) {
        Wh_Log(L"No offsets for %s", identity.c_str());
        return false;
    }

    // `hex offset<TAB>name` per line; a name the PDB doesn't have is left out.
    std::unordered_map<std::wstring, DWORD> offsets;
    for (size_t start = 0; start < text.size();) {
        size_t end = text.find('\n', start);
        if (end == std::string::npos) {
            end = text.size();
        }
        size_t tab = text.find('\t', start);
        if (tab != std::string::npos && tab < end) {
            offsets[Utf8(text.data() + tab + 1, end - tab - 1)] =
                strtoul(text.c_str() + start, nullptr, 16);
        }
        start = end + 1;
    }

    // All or nothing, so a module is never half hooked.
    std::vector<void*> addresses(count);
    for (size_t i = 0; i < count; i++) {
        for (const auto& name : hooks[i].symbols) {
            if (auto it = offsets.find(name); it != offsets.end()) {
                addresses[i] = (BYTE*)module + it->second;
                break;
            }
        }
        if (!addresses[i] && !hooks[i].optional) {
            Wh_Log(L"Missing symbol: %s", hooks[i].symbols[0].c_str());
            return false;
        }
    }
    for (size_t i = 0; i < count; i++) {
        if (!addresses[i]) {
            continue;
        }
        if (hooks[i].hookFunction) {
            if (!Wh_SetFunctionHook(addresses[i], hooks[i].hookFunction,
                                    hooks[i].originalFunction)) {
                return false;
            }
        } else if (hooks[i].originalFunction) {
            *hooks[i].originalFunction = addresses[i];
        }
    }
    return true;
}

namespace {

UINT SubclassMessage() {
    static UINT message = RegisterWindowMessageW(L"GlassBar_Subclass_" WH_MOD_ID);
    return message;
}

LRESULT CALLBACK SubclassWrapper(HWND hWnd, UINT msg, WPARAM wParam, LPARAM lParam, UINT_PTR id,
                                 DWORD_PTR refData) {
    if (msg == WM_NCDESTROY ||
        (msg == SubclassMessage() && !wParam && (UINT_PTR)lParam == id)) {
        RemoveWindowSubclass(hWnd, SubclassWrapper, id);
    }
    return ((WH_SUBCLASSPROC)id)(hWnd, msg, wParam, lParam, refData);
}

struct SubclassRequest {
    WH_SUBCLASSPROC proc;
    DWORD_PTR refData;
    BOOL result;
};

LRESULT CALLBACK SubclassHook(int code, WPARAM wParam, LPARAM lParam) {
    if (code == HC_ACTION) {
        auto cwp = (const CWPSTRUCT*)lParam;
        if (cwp->message == SubclassMessage() && cwp->wParam) {
            auto request = (SubclassRequest*)cwp->lParam;
            request->result = SetWindowSubclass(cwp->hwnd, SubclassWrapper,
                                                (UINT_PTR)request->proc, request->refData);
        }
    }
    return CallNextHookEx(nullptr, code, wParam, lParam);
}

}  // namespace

BOOL SetWindowSubclassFromAnyThread(HWND hWnd, WH_SUBCLASSPROC proc, DWORD_PTR refData) {
    DWORD thread = GetWindowThreadProcessId(hWnd, nullptr);
    if (!thread) {
        return FALSE;
    }
    if (thread == GetCurrentThreadId()) {
        return SetWindowSubclass(hWnd, SubclassWrapper, (UINT_PTR)proc, refData);
    }
    HHOOK hook = SetWindowsHookExW(WH_CALLWNDPROC, SubclassHook, nullptr, thread);
    if (!hook) {
        return FALSE;
    }
    SubclassRequest request{proc, refData, FALSE};
    SendMessageW(hWnd, SubclassMessage(), TRUE, (LPARAM)&request);
    UnhookWindowsHookEx(hook);
    return request.result;
}

void RemoveWindowSubclassFromAnyThread(HWND hWnd, WH_SUBCLASSPROC proc) {
    SendMessageW(hWnd, SubclassMessage(), FALSE, (LPARAM)proc);
}

}  // namespace WindhawkUtils

static DWORD Start() {
    std::lock_guard lock(g_commandMutex);
    if (!LoadConfig() || MH_Initialize() != MH_OK) {
        GB_Status = 2;
        return 0;
    }
    if (!Wh_ModInit()) {
        Wh_Log(L"Wh_ModInit failed");
        MH_Uninitialize();
        GB_Status = 2;
        return 0;
    }
    Wh_ApplyHookOperations();
    g_running = true;
    Wh_ModAfterInit();
    GB_Status = 1;
    return 0;
}

static DWORD WINAPI StartThread(LPVOID) {
    Start();
#ifdef GB_LATE
    // A window that was being created while the hooks went in is seen by
    // neither, so it is looked for again. A module starts once per thread, no
    // matter how often it is asked to.
    for (DWORD wait = 100; g_running && wait <= 3200; wait *= 2) {
        for (DWORD slept = 0; g_running && slept < wait; slept += 100) {
            Sleep(100);
        }
        std::lock_guard lock(g_commandMutex);
        if (g_running) {
            Wh_ModAfterInit();
        }
    }
#endif
    return 0;
}

// Started from FlixDesk.exe with CreateRemoteThread. 1: the settings changed,
// 2: undo everything and leave the process.
extern "C" __declspec(dllexport) DWORD WINAPI GB_Command(LPVOID command) {
    g_inside++;
    if ((ULONG_PTR)command == 2 && g_leaving.exchange(true)) {
        g_inside--;
        return 0;
    }
    {
        std::lock_guard lock(g_commandMutex);
        if ((ULONG_PTR)command == 1) {
            if (LoadConfig() && g_running) {
                Wh_ModSettingsChanged();
            }
            g_inside--;
            return 0;
        }
        if (g_running) {
            g_running = false;
            Wh_ModBeforeUninit();
            MH_DisableHook(MH_ALL_HOOKS);
            Wh_ModUninit();
            // Threads that were inside a hook get time to leave it before its
            // code and trampolines go away.
            Sleep(1000);
            MH_Uninitialize();
        }
        GB_Status = 3;
        if (g_logFile != INVALID_HANDLE_VALUE) {
            CloseHandle(g_logFile);
            g_logFile = INVALID_HANDLE_VALUE;
        }
    }
    WaitForSingleObject(g_startThread, INFINITE);
    CloseHandle(g_startThread);
    // A process that Windows had frozen runs all its calls at once when it
    // wakes up: the others leave first.
    while (g_inside > 1) {
        Sleep(50);
    }
    Sleep(200);
    FreeLibraryAndExitThread(g_self, 0);
}

#ifdef GB_NO_BEFORE_UNINIT
void Wh_ModBeforeUninit() {}
#endif

BOOL APIENTRY DllMain(HMODULE module, DWORD reason, LPVOID) {
    if (reason == DLL_PROCESS_ATTACH) {
        DisableThreadLibraryCalls(module);
        g_self = module;
        WCHAR path[MAX_PATH];
        DWORD length = GetModuleFileNameW(module, path, ARRAYSIZE(path));
        if (!length || length == ARRAYSIZE(path)) {
            return FALSE;
        }
        g_dir.assign(path, wcsrchr(path, L'\\') + 1);
        g_startThread = CreateThread(nullptr, 0, StartThread, nullptr, 0, nullptr);
        if (!g_startThread) {
            return FALSE;
        }
    }
    return TRUE;
}
