// Flix Desk: makes the toolbar of folder windows as clear as the rest of them.
// ExplorerBlurMica looks for it by a name that newer Windows builds changed.
// How it gets to the elements follows the Windhawk stylers. GPL-3.0.
#include <windows.h>
#undef GetCurrentTime

#include <initguid.h>
#include <ocidl.h>
#include <xamlom.h>
#include <winrt/Microsoft.UI.Dispatching.h>
#include <winrt/Microsoft.UI.Xaml.Controls.h>
#include <winrt/Microsoft.UI.Xaml.Media.h>
#include <winrt/Microsoft.UI.Xaml.h>
#include <winrt/Windows.Foundation.h>

#include <string>

namespace mux = winrt::Microsoft::UI::Xaml;
using mux::FrameworkElement;
using mux::Media::VisualTreeHelper;

namespace {

HMODULE g_self;

std::wstring Beside(PCWSTR file) {
    WCHAR path[MAX_PATH];
    GetModuleFileNameW(g_self, path, ARRAYSIZE(path));
    *(wcsrchr(path, L'\\') + 1) = 0;
    return path + std::wstring(file);
}

// ExplorerBlurMica reads its file again for each window, so this does too.
bool Wanted() {
    WCHAR value[16];
    GetPrivateProfileStringW(L"config", L"clearWinUIBg", L"true", value, ARRAYSIZE(value), Beside(L"config.ini").c_str());
    return _wcsicmp(value, L"true") == 0;
}

template <typename T>
void Clear(T const& element) {
    auto brush = element.Background().template try_as<mux::Media::SolidColorBrush>();
    if (!brush || brush.Color().A != 0) {
        element.Background(mux::Media::SolidColorBrush(winrt::Windows::UI::Color{0, 255, 255, 255}));
    }
}

// Clear, and again whenever Explorer gives it a color.
template <typename T>
void Keep(T const& element, mux::DependencyProperty const& background) {
    Clear(element);
    element.RegisterPropertyChangedCallback(background, [](mux::DependencyObject const& sender, mux::DependencyProperty const&) {
        try {
            Clear(sender.as<T>());
        } catch (...) {
        }
    });
}

void Found(FrameworkElement const& element) {
    auto name = element.Name();
    if (name != L"FileExplorerCommandBar" && name != L"FileExplorerSecondaryCommandBar") {
        return;
    }
    auto bar = element.try_as<mux::Controls::CommandBar>();
    if (!bar || !Wanted()) {
        return;
    }
    Keep(bar, mux::Controls::Control::BackgroundProperty());
    // The grid with both halves has a color of its own.
    if (name == L"FileExplorerCommandBar") {
        if (auto grid = VisualTreeHelper::GetParent(bar).try_as<mux::Controls::Grid>()) {
            Keep(grid, mux::Controls::Panel::BackgroundProperty());
        } else {
            bar.Loaded([](auto const& sender, auto const&) {
                try {
                    if (auto grid = VisualTreeHelper::GetParent(sender.template as<mux::DependencyObject>()).template try_as<mux::Controls::Grid>()) {
                        Clear(grid);
                    }
                } catch (...) {
                }
            });
        }
    }
}

struct Watcher : winrt::implements<Watcher, IVisualTreeServiceCallback2, winrt::non_agile> {
    winrt::com_ptr<IXamlDiagnostics> xaml;

    HRESULT STDMETHODCALLTYPE OnVisualTreeChange(ParentChildRelation, VisualElement element, VisualMutationType change) override try {
        if (change == Add) {
            winrt::Windows::Foundation::IInspectable object;
            winrt::check_hresult(xaml->GetIInspectableFromHandle(element.Handle, (::IInspectable**)winrt::put_abi(object)));
            if (auto e = object.try_as<FrameworkElement>()) {
                Found(e);
            }
        }
        return S_OK;
    } catch (...) {
        // An error would end the messages.
        return S_OK;
    }

    HRESULT STDMETHODCALLTYPE OnElementStateChanged(InstanceHandle, VisualElementState, LPCWSTR) noexcept override {
        return S_OK;
    }
};

// {5B1F2A64-0D4E-4B0B-9C39-6A5C7C0F6E21}
constexpr CLSID CLSID_Site = {0x5b1f2a64, 0x0d4e, 0x4b0b, {0x9c, 0x39, 0x6a, 0x5c, 0x7c, 0x0f, 0x6e, 0x21}};

struct Site : winrt::implements<Site, IObjectWithSite, winrt::non_agile> {
    winrt::com_ptr<IUnknown> site;

    HRESULT STDMETHODCALLTYPE SetSite(IUnknown* value) override try {
        site.copy_from(value);
        if (site) {
            auto watcher = winrt::make_self<Watcher>();
            watcher->xaml = site.as<IXamlDiagnostics>();
            // From this thread it would sometimes wait for itself.
            HANDLE thread = CreateThread(nullptr, 0, [](LPVOID p) -> DWORD {
                auto w = (Watcher*)p;  // stays for as long as Explorer runs
                HRESULT hr = w->xaml.as<IVisualTreeService3>()->AdviseVisualTreeChange(w);
                return hr;
            }, watcher.detach(), 0, nullptr);
            CloseHandle(thread);
        }
        return S_OK;
    } catch (...) {
        return winrt::to_hresult();
    }

    HRESULT STDMETHODCALLTYPE GetSite(REFIID riid, void** out) noexcept override {
        return site.as(riid, out);
    }
};

struct Factory : winrt::implements<Factory, IClassFactory, winrt::non_agile> {
    HRESULT STDMETHODCALLTYPE CreateInstance(IUnknown* outer, REFIID riid, void** out) override try {
        *out = nullptr;
        return outer ? CLASS_E_NOAGGREGATION : (HRESULT)winrt::make<Site>().as(riid, out);
    } catch (...) {
        return winrt::to_hresult();
    }

    HRESULT STDMETHODCALLTYPE LockServer(BOOL) noexcept override { return S_OK; }
};

// Explorer loads its toolbar's drawing part with the first folder window.
DWORD WINAPI Start(LPVOID) {
    HMODULE udk;
    while (!(udk = GetModuleHandleW(L"Microsoft.Internal.FrameworkUdk.dll")) || !GetModuleHandleW(L"Microsoft.UI.Xaml.dll")) {
        Sleep(250);
    }
    auto init = (decltype(&InitializeXamlDiagnosticsEx))GetProcAddress(udk, "InitializeXamlDiagnosticsEx");
    WCHAR self[MAX_PATH];
    GetModuleFileNameW(g_self, self, ARRAYSIZE(self));
    // The name of a connection that nobody uses yet has to be found by trying.
    for (int turn = 0; init && turn < 240; turn++) {
        HRESULT hr = E_FAIL;
        for (int i = 1; i < 200; i++) {
            WCHAR name[64];
            swprintf_s(name, L"WinUIVisualDiagConnection%d", i);
            hr = init(name, GetCurrentProcessId(), L"", self, CLSID_Site, nullptr);
            if (hr != HRESULT_FROM_WIN32(ERROR_NOT_FOUND)) {
                break;
            }
        }
        if (SUCCEEDED(hr)) {
            break;
        }
        Sleep(500);
    }
    return 0;
}

}  // namespace

#pragma clang diagnostic ignored "-Wdll-attribute-on-redeclaration"
__declspec(dllexport) STDAPI DllGetClassObject(REFCLSID id, REFIID riid, LPVOID* out) {
    *out = nullptr;
    return id == CLSID_Site ? (HRESULT)winrt::make<Factory>().as(riid, out) : CLASS_E_CLASSNOTAVAILABLE;
}

__declspec(dllexport) STDAPI DllCanUnloadNow() {
    return S_FALSE;
}

BOOL WINAPI DllMain(HINSTANCE self, DWORD reason, LPVOID) {
    if (reason == DLL_PROCESS_ATTACH) {
        g_self = self;
        DisableThreadLibraryCalls(self);
        HMODULE stay;
        GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_PIN | GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, (PCWSTR)self, &stay);
        CloseHandle(CreateThread(nullptr, 0, Start, nullptr, 0, nullptr));
    }
    return TRUE;
}
