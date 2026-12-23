// Flix Desk: the taskbar's transparency (what TranslucentTB did). The way the
// background is swapped and Task View is watched follows TranslucentTB. GPL-3.0.
#include <windhawk_utils.h>
#undef GetCurrentTime

#include <servprov.h>
#include <winrt/Windows.Foundation.h>
#include <winrt/Windows.System.h>
#include <winrt/Windows.UI.Xaml.Controls.h>
#include <winrt/Windows.UI.Xaml.Media.h>
#include <winrt/Windows.UI.Xaml.Shapes.h>

#include <atomic>
#include <string>
#include <vector>

#include "glass.h"

namespace wf = winrt::Windows::Foundation;
namespace wux = winrt::Windows::UI::Xaml;
using wux::FrameworkElement;
using wux::Media::VisualTreeHelper;
using wux::Shapes::Shape;

enum MULTITASKING_VIEW_TYPES : int { MVT_NONE = 0, MVT_ALL_UP_VIEW = 2 };

struct __declspec(uuid("c59a7a3c-0676-4526-8192-5d0bf9b89b95")) IMultitaskingViewVisibilityNotification
    : IUnknown {
    virtual HRESULT STDMETHODCALLTYPE MultitaskingViewShown(MULTITASKING_VIEW_TYPES flags) = 0;
    virtual HRESULT STDMETHODCALLTYPE MultitaskingViewDismissed(MULTITASKING_VIEW_TYPES flags) = 0;
};

struct __declspec(uuid("ac11cda3-1601-4ad7-a40e-fe2ced187307")) IMultitaskingViewVisibilityService
    : IUnknown {
    virtual HRESULT STDMETHODCALLTYPE IsViewVisible(MULTITASKING_VIEW_TYPES flags,
                                                    MULTITASKING_VIEW_TYPES* shown) = 0;
    virtual HRESULT STDMETHODCALLTYPE Register(IMultitaskingViewVisibilityNotification* sink,
                                               DWORD* cookie) = 0;
    virtual HRESULT STDMETHODCALLTYPE Unregister(DWORD cookie) = 0;
};

#ifdef __CRT_UUID_DECL
__CRT_UUID_DECL(IMultitaskingViewVisibilityNotification, 0xc59a7a3c, 0x0676, 0x4526, 0x81, 0x92,
                0x5d, 0x0b, 0xf9, 0xb8, 0x9b, 0x95)
__CRT_UUID_DECL(IMultitaskingViewVisibilityService, 0xac11cda3, 0x1601, 0x4ad7, 0xa4, 0x0e, 0xfe,
                0x2c, 0xed, 0x18, 0x73, 0x07)
#endif

namespace {

enum class Mode { Normal, Clear, Acrylic };

struct {
    Mode mode;
    winrt::Windows::UI::Color tint;
    bool line;
    bool taskViewNormal;
} g_glass;

struct Part {
    winrt::weak_ref<Shape> shape;
    wux::Media::Brush original{nullptr};
    int64_t token = 0;
};

struct Taskbar {
    winrt::weak_ref<FrameworkElement> frame;
    Part fill, line;
};

// Touched on the taskbar's thread only.
std::vector<Taskbar> g_taskbars;
bool g_changing;

winrt::Windows::System::DispatcherQueue g_queue{nullptr};
std::atomic<bool> g_taskView, g_stopped;
HANDLE g_taskViewThread;

void LoadGlassSettings() {
    PCWSTR mode = Wh_GetStringSetting(L"glassMode");
    g_glass.mode = wcscmp(mode, L"clear") == 0     ? Mode::Clear
                   : wcscmp(mode, L"acrylic") == 0 ? Mode::Acrylic
                                                   : Mode::Normal;
    Wh_FreeStringSetting(mode);
    // #RRGGBBAA
    PCWSTR tint = Wh_GetStringSetting(L"glassTint");
    unsigned long value = wcstoul(*tint == L'#' ? tint + 1 : tint, nullptr, 16);
    Wh_FreeStringSetting(tint);
    g_glass.tint = {(BYTE)value, (BYTE)(value >> 24), (BYTE)(value >> 16), (BYTE)(value >> 8)};
    g_glass.line = Wh_GetIntSetting(L"glassLine");
    g_glass.taskViewNormal = Wh_GetIntSetting(L"glassTaskViewNormal");
}

FrameworkElement FindByClass(FrameworkElement const& element, std::wstring_view name, int depth) {
    int count = VisualTreeHelper::GetChildrenCount(element);
    for (int i = 0; i < count; i++) {
        auto child = VisualTreeHelper::GetChild(element, i).try_as<FrameworkElement>();
        if (!child) {
            continue;
        }
        if (winrt::get_class_name(child) == name) {
            return child;
        }
        if (depth > 1) {
            if (auto found = FindByClass(child, name, depth - 1)) {
                return found;
            }
        }
    }
    return nullptr;
}

Shape FindShape(FrameworkElement const& element, std::wstring_view name, int depth) {
    int count = VisualTreeHelper::GetChildrenCount(element);
    for (int i = 0; i < count; i++) {
        auto child = VisualTreeHelper::GetChild(element, i).try_as<FrameworkElement>();
        if (!child) {
            continue;
        }
        if (child.Name() == name) {
            return child.try_as<Shape>();
        }
        if (depth > 1) {
            if (auto found = FindShape(child, name, depth - 1)) {
                return found;
            }
        }
    }
    return nullptr;
}

void SetFill(Shape const& shape, wux::Media::Brush const& brush) {
    g_changing = true;
    shape.Fill(brush);
    g_changing = false;
}

void ApplyTo(Taskbar const& taskbar) {
    bool taskView = g_taskView && g_glass.taskViewNormal;
    bool stock = g_stopped || g_glass.mode == Mode::Normal || taskView;
    if (auto shape = taskbar.fill.shape.get(); shape && taskbar.fill.original) {
        if (stock) {
            SetFill(shape, taskbar.fill.original);
        } else if (g_glass.mode == Mode::Acrylic) {
            wux::Media::AcrylicBrush brush;
            // Backdrop, not HostBackdrop: the taskbar's window is see-through,
            // so this shows the desktop and stays on when the window isn't active.
            brush.BackgroundSource(wux::Media::AcrylicBackgroundSource::Backdrop);
            brush.TintColor(g_glass.tint);
            SetFill(shape, brush);
        } else {
            SetFill(shape, wux::Media::SolidColorBrush(g_glass.tint));
        }
    }
    if (auto shape = taskbar.line.shape.get(); shape && taskbar.line.original) {
        if (g_stopped || g_glass.line || taskView) {
            SetFill(shape, taskbar.line.original);
        } else {
            SetFill(shape, wux::Media::SolidColorBrush(winrt::Windows::UI::Color{}));
        }
    }
}

void ApplyToAll() {
    std::erase_if(g_taskbars, [](const Taskbar& taskbar) { return !taskbar.frame.get(); });
    for (const auto& taskbar : g_taskbars) {
        try {
            ApplyTo(taskbar);
        } catch (winrt::hresult_error const& ex) {
            Wh_Log(L"Error %08X", ex.code().value);
        }
    }
}

// Windows puts its own brush back at times, such as when the theme changes.
void OnFillChanged(wux::DependencyObject const& sender, wux::DependencyProperty const&) {
    if (g_changing || g_stopped) {
        return;
    }
    for (auto& taskbar : g_taskbars) {
        for (Part* part : {&taskbar.fill, &taskbar.line}) {
            if (auto shape = part->shape.get(); shape && shape == sender) {
                part->original = shape.Fill();
                ApplyTo(taskbar);
                return;
            }
        }
    }
}

void Watch(Part& part, Shape const& shape) {
    part.shape = shape;
    part.original = shape.Fill();
    part.token = shape.RegisterPropertyChangedCallback(Shape::FillProperty(), OnFillChanged);
}

// The XAML is see-through now, but the window under it still paints itself.
LRESULT CALLBACK TaskbarProc(HWND hWnd, UINT msg, WPARAM wParam, LPARAM lParam, DWORD_PTR) {
    if (msg == WM_PAINT && g_glass.mode != Mode::Normal && !g_stopped) {
        RECT rect;
        if (GetClientRect(hWnd, &rect)) {
            if (HDC dc = GetDCEx(hWnd, nullptr, DCX_WINDOW | DCX_CACHE)) {
                FillRect(dc, &rect, (HBRUSH)GetStockObject(BLACK_BRUSH));
                ReleaseDC(hWnd, dc);
            }
        }
    }
    return DefSubclassProc(hWnd, msg, wParam, lParam);
}

template <typename Callback>
void ForEachTaskbarWindow(Callback callback) {
    EnumWindows(
        [](HWND hWnd, LPARAM param) -> BOOL {
            DWORD process;
            WCHAR name[32];
            if (GetWindowThreadProcessId(hWnd, &process) && process == GetCurrentProcessId() &&
                GetClassNameW(hWnd, name, ARRAYSIZE(name)) &&
                (_wcsicmp(name, L"Shell_TrayWnd") == 0 ||
                 _wcsicmp(name, L"Shell_SecondaryTrayWnd") == 0)) {
                (*(Callback*)param)(hWnd);
            }
            return TRUE;
        },
        (LPARAM)&callback);
}

void SubclassTaskbars() {
    ForEachTaskbarWindow([](HWND hWnd) {
        WindhawkUtils::SetWindowSubclassFromAnyThread(hWnd, TaskbarProc, 0);
        InvalidateRect(hWnd, nullptr, TRUE);
    });
}

struct TaskViewSink
    : winrt::implements<TaskViewSink, IMultitaskingViewVisibilityNotification> {
    HRESULT STDMETHODCALLTYPE MultitaskingViewShown(MULTITASKING_VIEW_TYPES flags) override {
        return Changed(flags, true);
    }
    HRESULT STDMETHODCALLTYPE MultitaskingViewDismissed(MULTITASKING_VIEW_TYPES flags) override {
        return Changed(flags, false);
    }
    HRESULT Changed(MULTITASKING_VIEW_TYPES flags, bool shown) {
        if ((flags & MVT_ALL_UP_VIEW) && g_taskView.exchange(shown) != shown && g_queue) {
            g_queue.TryEnqueue(ApplyToAll);
        }
        return S_OK;
    }
};

DWORD WINAPI TaskViewThread(LPVOID) {
    static constexpr CLSID kImmersiveShell = {
        0xC2F03A33, 0x21F5, 0x47FA, {0xB4, 0xBB, 0x15, 0x63, 0x62, 0xA2, 0xF2, 0x39}};
    static constexpr GUID kService = {
        0x785702DD, 0xB8EF, 0x469F, {0x8C, 0x19, 0xE9, 0x1B, 0x5F, 0x4C, 0xA5, 0x64}};
    // Makes the message queue, so a WM_QUIT sent early isn't lost.
    MSG msg;
    PeekMessageW(&msg, nullptr, WM_USER, WM_USER, PM_NOREMOVE);
    if (FAILED(CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED))) {
        return 0;
    }
    {
        winrt::com_ptr<IMultitaskingViewVisibilityService> service;
        // At sign-in the shell takes a while to have this ready.
        for (int i = 0; i < 60 && !service && !g_stopped; i++) {
            winrt::com_ptr<IServiceProvider> provider;
            if (FAILED(CoCreateInstance(kImmersiveShell, nullptr, CLSCTX_INPROC_SERVER,
                                        __uuidof(IServiceProvider), provider.put_void())) ||
                FAILED(provider->QueryService(kService,
                                              __uuidof(IMultitaskingViewVisibilityService),
                                              service.put_void()))) {
                service = nullptr;
                Sleep(500);
            }
        }
        DWORD cookie = 0;
        if (service && !g_stopped) {
            auto sink = winrt::make<TaskViewSink>();
            HRESULT hr = service->Register(sink.get(), &cookie);
            Wh_Log(L"Task View watch: %08X", hr);
            if (SUCCEEDED(hr)) {
                while (GetMessageW(&msg, nullptr, 0, 0) > 0) {
                    DispatchMessageW(&msg);
                }
                service->Unregister(cookie);
            }
        } else {
            Wh_Log(L"Task View service not available");
        }
    }
    CoUninitialize();
    return 0;
}

}  // namespace

void GlassOnTaskbarFrame(void* pThis) try {
    if (g_stopped) {
        return;
    }
    FrameworkElement frame{nullptr};
    ((IUnknown*)pThis)->QueryInterface(winrt::guid_of<FrameworkElement>(), winrt::put_abi(frame));
    if (!frame) {
        return;
    }
    for (const auto& taskbar : g_taskbars) {
        if (taskbar.frame.get() == frame && taskbar.fill.shape.get()) {
            return;
        }
    }
    auto background = FindByClass(frame, L"Taskbar.TaskbarBackground", 3);
    if (!background) {
        return;
    }
    auto fill = FindShape(background, L"BackgroundFill", 3);
    auto line = FindShape(background, L"BackgroundStroke", 3);
    if (!fill) {
        return;
    }
    std::erase_if(g_taskbars, [&](const Taskbar& taskbar) {
        auto known = taskbar.frame.get();
        return !known || known == frame;
    });
    Wh_Log(L"Taskbar found, line=%d", !!line);
    auto& taskbar = g_taskbars.emplace_back();
    taskbar.frame = frame;
    Watch(taskbar.fill, fill);
    if (line) {
        Watch(taskbar.line, line);
    }
    if (!g_queue) {
        g_queue = winrt::Windows::System::DispatcherQueue::GetForCurrentThread();
    }
    ApplyTo(taskbar);
    if (g_queue) {
        g_queue.TryEnqueue(SubclassTaskbars);
    }
} catch (...) {
    Wh_Log(L"Error %08X", (unsigned)winrt::to_hresult().value);
}

void GlassStart() {
    LoadGlassSettings();
    g_taskViewThread = CreateThread(nullptr, 0, TaskViewThread, nullptr, 0, nullptr);
}

void GlassSettingsChanged() {
    if (!g_queue) {
        LoadGlassSettings();
        return;
    }
    g_queue.TryEnqueue([] {
        LoadGlassSettings();
        ApplyToAll();
        SubclassTaskbars();
    });
}

void GlassStop() {
    g_stopped = true;
    if (g_taskViewThread) {
        PostThreadMessageW(GetThreadId(g_taskViewThread), WM_QUIT, 0, 0);
        WaitForSingleObject(g_taskViewThread, 5000);
        CloseHandle(g_taskViewThread);
        g_taskViewThread = nullptr;
    }
    if (!g_queue) {
        return;
    }
    HANDLE done = CreateEventW(nullptr, TRUE, FALSE, nullptr);
    bool queued = g_queue.TryEnqueue([done] {
        for (auto& taskbar : g_taskbars) {
            for (Part* part : {&taskbar.fill, &taskbar.line}) {
                if (auto shape = part->shape.get(); shape && part->token) {
                    shape.UnregisterPropertyChangedCallback(Shape::FillProperty(), part->token);
                }
            }
        }
        ApplyToAll();
        g_taskbars.clear();
        SetEvent(done);
    });
    if (queued) {
        WaitForSingleObject(done, 5000);
    }
    CloseHandle(done);
    ForEachTaskbarWindow([](HWND hWnd) {
        WindhawkUtils::RemoveWindowSubclassFromAnyThread(hWnd, TaskbarProc);
        InvalidateRect(hWnd, nullptr, TRUE);
    });
    g_queue = nullptr;
}
