// Flix Desk engine: a small stand-in for the Windhawk mod API, so the mods' own
// code runs inside Flix Desk with no Windhawk installed. GPL-3.0.
#pragma once
#include <windows.h>

typedef struct tagWH_DISASM_RESULT {
    size_t length;
    char text[96];
} WH_DISASM_RESULT;

typedef struct tagWH_GET_URL_CONTENT_OPTIONS {
    size_t optionsSize;
    PCWSTR targetFilePath;
} WH_GET_URL_CONTENT_OPTIONS;

typedef struct tagWH_URL_CONTENT {
    const char* data;
    size_t length;
    int statusCode;
} WH_URL_CONTENT;

typedef struct tagWH_HOOK_SYMBOLS_OPTIONS {
    size_t optionsSize;
    PCWSTR symbolServer;
    BOOL noUndecoratedSymbols;
    PCWSTR onlineCacheUrl;
} WH_HOOK_SYMBOLS_OPTIONS;

extern bool g_gbLog;
void GbLog(PCWSTR format, ...);
#define Wh_Log(message, ...)                                               \
    do {                                                                   \
        if (g_gbLog) {                                                     \
            GbLog(L"[%d:%S]: " message, __LINE__, __FUNCTION__,            \
                  ##__VA_ARGS__);                                          \
        }                                                                  \
    } while (0)

int Wh_GetIntSetting(PCWSTR valueName, ...);
PCWSTR Wh_GetStringSetting(PCWSTR valueName, ...);
void Wh_FreeStringSetting(PCWSTR string);

// Values a mod keeps for itself. In memory only: nothing here has to outlive
// the process.
int Wh_GetIntValue(PCWSTR valueName, int defaultValue);
BOOL Wh_SetIntValue(PCWSTR valueName, int value);
size_t Wh_GetBinaryValue(PCWSTR valueName, void* buffer, size_t bufferSize);
BOOL Wh_SetBinaryValue(PCWSTR valueName, const void* buffer, size_t bufferSize);
size_t Wh_GetModStoragePath(PWSTR pathBuffer, size_t bufferChars);

BOOL Wh_SetFunctionHook(void* target, void* hook, void** original);
BOOL Wh_ApplyHookOperations();
BOOL Wh_Disasm(void* address, WH_DISASM_RESULT* result);

// Flix Desk's engine never goes online from inside Windows' own processes.
const WH_URL_CONTENT* Wh_GetUrlContent(PCWSTR url, const WH_GET_URL_CONTENT_OPTIONS* options);
void Wh_FreeUrlContent(const WH_URL_CONTENT* content);

BOOL Wh_ModInit();
void Wh_ModAfterInit();
void Wh_ModBeforeUninit();
void Wh_ModUninit();
void Wh_ModSettingsChanged();
