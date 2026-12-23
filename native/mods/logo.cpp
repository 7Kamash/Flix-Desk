// Flix Desk: the Start button's logo and the magnifying glass of the search
// button in colors of one's own. Their drawings stay Windows' own, with all
// that moves in them: only the brushes are exchanged, and put back at the end.
// How it gets to the taskbar's elements follows the Windhawk stylers. GPL-3.0.
#include <windows.h>
#undef GetCurrentTime

#include <initguid.h>
#include <ocidl.h>
#include <xamlom.h>
#include <winrt/Windows.Foundation.h>
#include <winrt/Windows.Foundation.Collections.h>
#include <winrt/Windows.System.h>
#include <winrt/Windows.UI.h>
#include <winrt/Windows.UI.Composition.h>
#include <winrt/Windows.UI.Xaml.h>
#include <winrt/Windows.UI.Xaml.Automation.h>
#include <winrt/Windows.UI.Xaml.Controls.h>
#include <winrt/Windows.UI.Xaml.Hosting.h>
#include <winrt/Windows.UI.Xaml.Input.h>
#include <winrt/Windows.UI.Xaml.Media.h>

#include <algorithm>
#include <atomic>
#include <cmath>
#include <optional>
#include <string>
#include <vector>

namespace wux = winrt::Windows::UI::Xaml;
namespace wuc = winrt::Windows::UI::Composition;
namespace ws = winrt::Windows::System;
using winrt::Windows::UI::Color;
using wux::FrameworkElement;
using wux::Media::VisualTreeHelper;

extern "C" __declspec(dllexport) volatile LONG GB_Status = 0;

namespace {

HMODULE g_self;
HANDLE g_thread;
HWND g_window;
std::atomic<bool> g_leaving;
std::atomic<int> g_frameCount;

// ---- settings: config\gb-logo.cfg next to this file

SRWLOCK g_lock = SRWLOCK_INIT;
std::optional<Color> g_colors[2];  // Start, search

std::wstring Beside(PCWSTR file) {
    WCHAR path[MAX_PATH];
    GetModuleFileNameW(g_self, path, ARRAYSIZE(path));
    *(wcsrchr(path, L'\\') + 1) = 0;
    return path + std::wstring(file);
}

void ReadSettings() {
    std::string text;
    HANDLE file = CreateFileW(Beside(L"config\\gb-logo.cfg").c_str(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, nullptr, OPEN_EXISTING, 0, nullptr);
    if (file == INVALID_HANDLE_VALUE) {
        return;
    }
    char buffer[1024];
    DWORD size = 0;
    if (ReadFile(file, buffer, sizeof(buffer), &size, nullptr)) {
        text.assign(buffer, size);
    }
    CloseHandle(file);
    auto color = [&](std::string const& key) -> std::optional<Color> {
        size_t at = ("\n" + text).find("\n" + key + "=#");
        if (at == std::string::npos) {
            return std::nullopt;
        }
        std::string digits = text.substr(at + key.size() + 2, 6);
        if (digits.size() != 6 || digits.find_first_not_of("0123456789abcdefABCDEF") != std::string::npos) {
            return std::nullopt;
        }
        unsigned long v = strtoul(digits.c_str(), nullptr, 16);
        return Color{255, (BYTE)(v >> 16), (BYTE)(v >> 8), (BYTE)v};
    };
    AcquireSRWLockExclusive(&g_lock);
    g_colors[0] = color("start");
    g_colors[1] = color("search");
    ReleaseSRWLockExclusive(&g_lock);
}

std::optional<Color> Wanted(int which) {
    AcquireSRWLockShared(&g_lock);
    auto color = g_colors[which];
    ReleaseSRWLockShared(&g_lock);
    return color;
}

// ---- colors

struct Hsl {
    float h, s, l;
};

Hsl ToHsl(Color c) {
    float r = c.R / 255.f, g = c.G / 255.f, b = c.B / 255.f;
    float high = (std::max)({r, g, b}), low = (std::min)({r, g, b}), d = high - low;
    Hsl out{0, 0, (high + low) / 2};
    if (d > 0) {
        out.s = d / (1 - std::fabs(2 * out.l - 1));
        out.h = high == r ? std::fmod((g - b) / d + 6, 6.f) : high == g ? (b - r) / d + 2 : (r - g) / d + 4;
    }
    return out;
}

Color ToColor(Hsl v, BYTE alpha) {
    auto part = [&](float n) {
        float k = std::fmod(n + v.h * 2, 12.f);
        float a = v.s * (std::min)(v.l, 1 - v.l);
        return (BYTE)std::lround(255 * (v.l - a * (std::max)(-1.f, (std::min)({k - 3, 9 - k, 1.f}))));
    };
    return {alpha, part(0), part(8), part(4)};
}

bool Colorful(Color c) {
    return (std::max)({c.R, c.G, c.B}) - (std::min)({c.R, c.G, c.B}) > 40;
}

// The layers that only cut others to shape are drawn in this color.
bool Cutter(Color c) {
    return c.R == 255 && !c.G && !c.B;
}

// What one drawing is painted with, before and after.
struct Palette {
    Color wanted;
    bool gray;     // a drawing without any color of its own is colored as a whole
    float middle;  // its shades stay as far from each other as they were

    bool Takes(Color c) const { return !Cutter(c) && (gray || Colorful(c)); }

    Color operator()(Color c) const {
        if (!Takes(c)) {
            return c;
        }
        Hsl to = ToHsl(wanted);
        to.l = std::clamp(to.l + (ToHsl(c).l - middle) * .8f, 0.f, 1.f);
        return ToColor(to, c.A);
    }
};

// ---- the drawings; all of this on the taskbar's thread

// Goes through all shapes of a drawing, also those that are drawn into a
// layer first and put on the screen by an effect.
struct Walk {
    std::vector<void*> seen;
    std::vector<wuc::CompositionSpriteShape> shapes;

    void Shape(wuc::CompositionShape const& shape) {
        if (auto sprite = shape.try_as<wuc::CompositionSpriteShape>()) {
            shapes.push_back(sprite);
        } else if (auto box = shape.try_as<wuc::CompositionContainerShape>()) {
            for (auto child : box.Shapes()) {
                Shape(child);
            }
        }
    }

    void Brush(wuc::CompositionBrush const& brush) {
        if (auto effect = brush.try_as<wuc::CompositionEffectBrush>()) {
            for (PCWSTR name : {L"destination", L"source"}) {
                try {
                    Brush(effect.GetSourceParameter(name));
                } catch (...) {
                }
            }
        } else if (auto mask = brush.try_as<wuc::CompositionMaskBrush>()) {
            Brush(mask.Source());
        } else if (auto picture = brush.try_as<wuc::CompositionSurfaceBrush>()) {
            if (auto surface = picture.Surface().try_as<wuc::CompositionVisualSurface>()) {
                Visual(surface.SourceVisual());
            }
        }
    }

    void Visual(wuc::Visual const& visual) {
        if (!visual || seen.size() > 2000) {
            return;
        }
        void* self = winrt::get_abi(visual.as<winrt::Windows::Foundation::IUnknown>());
        if (std::find(seen.begin(), seen.end(), self) != seen.end()) {
            return;
        }
        seen.push_back(self);
        if (auto drawing = visual.try_as<wuc::ShapeVisual>()) {
            for (auto shape : drawing.Shapes()) {
                Shape(shape);
            }
        }
        if (auto sprite = visual.try_as<wuc::SpriteVisual>()) {
            Brush(sprite.Brush());
        }
        if (auto box = visual.try_as<wuc::ContainerVisual>()) {
            for (auto child : box.Children()) {
                Visual(child);
            }
        }
    }
};

template <typename F>
void EachColor(wuc::CompositionBrush const& brush, F f) {
    if (auto plain = brush.try_as<wuc::CompositionColorBrush>()) {
        f(plain.Color());
    } else if (auto shades = brush.try_as<wuc::CompositionGradientBrush>()) {
        for (auto stop : shades.ColorStops()) {
            f(stop.Color());
        }
    }
}

// A brush of our own next to each of Windows', so that what Windows does to
// its brushes later neither gets lost nor shows.
wuc::CompositionBrush Repaint(wuc::CompositionBrush const& brush, Palette const& palette) {
    bool any = false;
    EachColor(brush, [&](Color c) { any |= palette.Takes(c); });
    if (!any) {
        return nullptr;
    }
    auto compositor = brush.Compositor();
    if (auto plain = brush.try_as<wuc::CompositionColorBrush>()) {
        return compositor.CreateColorBrush(palette(plain.Color()));
    }
    auto from = brush.as<wuc::CompositionGradientBrush>();
    wuc::CompositionGradientBrush to{nullptr};
    if (auto line = from.try_as<wuc::CompositionLinearGradientBrush>()) {
        auto copy = compositor.CreateLinearGradientBrush();
        copy.StartPoint(line.StartPoint());
        copy.EndPoint(line.EndPoint());
        to = copy;
    } else if (auto round = from.try_as<wuc::CompositionRadialGradientBrush>()) {
        auto copy = compositor.CreateRadialGradientBrush();
        copy.EllipseCenter(round.EllipseCenter());
        copy.EllipseRadius(round.EllipseRadius());
        copy.GradientOriginOffset(round.GradientOriginOffset());
        to = copy;
    } else {
        return nullptr;
    }
    to.MappingMode(from.MappingMode());
    to.ExtendMode(from.ExtendMode());
    to.InterpolationSpace(from.InterpolationSpace());
    to.AnchorPoint(from.AnchorPoint());
    to.CenterPoint(from.CenterPoint());
    to.Offset(from.Offset());
    to.RotationAngle(from.RotationAngle());
    to.Scale(from.Scale());
    to.TransformMatrix(from.TransformMatrix());
    for (auto stop : from.ColorStops()) {
        to.ColorStops().Append(compositor.CreateColorGradientStop(stop.Offset(), palette(stop.Color())));
    }
    return to;
}

struct Painted {
    wuc::CompositionSpriteShape shape;
    wuc::CompositionBrush before, after;
};

struct Icon {
    int which;
    winrt::weak_ref<FrameworkElement> element;
    std::vector<void*> drawing;  // which one was painted
    std::vector<Painted> painted;
    bool letter = false;  // a character of a font
    winrt::Windows::Foundation::IInspectable foreground{nullptr};
};

struct Frame {
    winrt::weak_ref<FrameworkElement> element;
    winrt::event_token layout, theme, pointer;
};

std::vector<Icon> g_icons;
std::vector<Frame> g_frames;
ws::DispatcherQueue g_queue{nullptr};
ws::DispatcherQueueTimer g_timer{nullptr};
winrt::event_token g_tick;

void Restore(Icon& icon) {
    for (auto const& p : icon.painted) {
        try {
            if (p.shape.FillBrush() == p.after) {
                p.shape.FillBrush(p.before);
            }
        } catch (...) {
        }
    }
    icon.painted.clear();
    icon.drawing.clear();
    if (icon.letter) {
        icon.letter = false;
        if (auto e = icon.element.get()) {
            auto property = wux::Controls::IconElement::ForegroundProperty();
            if (icon.foreground == wux::DependencyProperty::UnsetValue()) {
                e.ClearValue(property);
            } else {
                e.SetValue(property, icon.foreground);
            }
        }
    }
}

// Which drawings are in the player at the moment. Windows puts others in when
// it goes from light to dark, for one.
std::vector<void*> Inside(wuc::Visual const& root) {
    std::vector<void*> out;
    auto add = [&](auto& self, wuc::Visual const& visual, int depth) -> void {
        out.push_back(winrt::get_abi(visual.as<winrt::Windows::Foundation::IUnknown>()));
        if (auto box = visual.try_as<wuc::ContainerVisual>(); box && depth) {
            for (auto child : box.Children()) {
                self(self, child, depth - 1);
            }
        }
    };
    add(add, root, 2);
    return out;
}

void Paint(Icon& icon, FrameworkElement const& element) {
    auto wanted = Wanted(icon.which);
    if (auto letter = element.try_as<wux::Controls::IconElement>()) {
        if (!wanted) {
            Restore(icon);
        } else if (!icon.letter) {
            icon.foreground = letter.ReadLocalValue(wux::Controls::IconElement::ForegroundProperty());
            icon.letter = true;
            letter.Foreground(wux::Media::SolidColorBrush(*wanted));
        }
        return;
    }
    auto root = wux::Hosting::ElementCompositionPreview::GetElementChildVisual(element);
    if (!wanted || !root) {
        Restore(icon);
        return;
    }
    auto inside = Inside(root);
    if (inside == icon.drawing) {
        return;
    }
    Restore(icon);
    Walk walk;
    walk.Visual(root);
    Palette palette{*wanted, true, 0};
    for (auto const& shape : walk.shapes) {
        EachColor(shape.FillBrush(), [&](Color c) { palette.gray &= !Colorful(c) || Cutter(c); });
    }
    float sum = 0;
    int count = 0;
    for (auto const& shape : walk.shapes) {
        EachColor(shape.FillBrush(), [&](Color c) {
            if (c.A && palette.Takes(c)) {
                sum += ToHsl(c).l;
                count++;
            }
        });
    }
    if (!count) {
        return;  // nothing is drawn yet
    }
    palette.middle = sum / count;
    for (auto const& shape : walk.shapes) {
        auto before = shape.FillBrush();
        if (auto after = Repaint(before, palette)) {
            shape.FillBrush(after);
            icon.painted.push_back({shape, before, after});
        }
    }
    icon.drawing = std::move(inside);
}

// Where the two buttons are is the taskbar's business: looked for from its
// frame on, past the buttons of the programs.
void Look(wux::DependencyObject const& parent, int which, int depth) {
    int count = VisualTreeHelper::GetChildrenCount(parent);
    for (int i = 0; i < count; i++) {
        auto child = VisualTreeHelper::GetChild(parent, i).try_as<FrameworkElement>();
        if (!child) {
            continue;
        }
        auto name = winrt::get_class_name(child);
        std::wstring_view type = name;
        int inside = which;
        if (which < 0) {
            if (type == L"Taskbar.TaskListButton" || type.starts_with(L"SystemTray.")) {
                continue;
            }
            if (type.starts_with(L"SearchUx.SearchUI.")) {
                inside = 1;
            } else if (wux::Automation::AutomationProperties::GetAutomationId(child) == L"StartButton") {
                inside = 0;
            }
        } else if (type.ends_with(L".AnimatedVisualPlayer") || type.ends_with(L".FontIcon")) {
            auto known = std::find_if(g_icons.begin(), g_icons.end(), [&](Icon const& icon) { return icon.element.get() == child; });
            if (known == g_icons.end()) {
                known = g_icons.insert(known, Icon{which, child});
            }
            Paint(*known, child);
            continue;
        }
        if (depth) {
            Look(child, inside, depth - 1);
        }
    }
}

void LookAll() {
    std::erase_if(g_icons, [](Icon const& icon) { return !icon.element.get(); });
    std::erase_if(g_frames, [](Frame const& frame) { return !frame.element.get(); });
    g_frameCount = (int)g_frames.size();
    for (auto const& frame : g_frames) {
        try {
            if (auto element = frame.element.get()) {
                Look(element, -1, 12);
            }
        } catch (...) {
        }
    }
}

// Once for all that happens within this time.
void Soon() {
    if (g_timer && !g_timer.IsRunning()) {
        g_timer.Start();
    }
}

void AddFrame(FrameworkElement const& element) {
    if (!g_queue) {
        g_queue = ws::DispatcherQueue::GetForCurrentThread();
        g_timer = g_queue.CreateTimer();
        g_timer.Interval(std::chrono::milliseconds(300));
        g_timer.IsRepeating(false);
        g_tick = g_timer.Tick([](auto const&, auto const&) { LookAll(); });
    }
    for (auto const& frame : g_frames) {
        if (frame.element.get() == element) {
            return;
        }
    }
    Frame frame{element};
    frame.layout = element.LayoutUpdated([](auto const&, auto const&) { Soon(); });
    frame.theme = element.ActualThemeChanged([](auto const&, auto const&) { Soon(); });
    frame.pointer = element.PointerEntered([](auto const&, auto const&) { Soon(); });
    g_frames.push_back(frame);
    g_frameCount = (int)g_frames.size();
    Soon();
}

void RestoreAll() {
    for (auto& icon : g_icons) {
        try {
            Restore(icon);
        } catch (...) {
        }
    }
    g_icons.clear();
}

void Leave() {
    if (g_timer) {
        g_timer.Stop();
        g_timer.Tick(g_tick);
        g_timer = nullptr;
    }
    for (auto const& frame : g_frames) {
        if (auto element = frame.element.get()) {
            element.LayoutUpdated(frame.layout);
            element.ActualThemeChanged(frame.theme);
            element.PointerEntered(frame.pointer);
        }
    }
    g_frames.clear();
    RestoreAll();
}

// Runs it on the taskbar's thread and waits for it.
bool OnTaskbar(void (*work)()) {
    if (!g_queue) {
        return true;
    }
    winrt::handle done{CreateEventW(nullptr, TRUE, FALSE, nullptr)};
    HANDLE copy;
    DuplicateHandle(GetCurrentProcess(), done.get(), GetCurrentProcess(), &copy, 0, FALSE, DUPLICATE_SAME_ACCESS);
    if (!g_queue.TryEnqueue([work, copy] {
            try {
                work();
            } catch (...) {
            }
            SetEvent(copy);
            CloseHandle(copy);
        })) {
        CloseHandle(copy);
        return false;
    }
    return WaitForSingleObject(done.get(), 5000) == WAIT_OBJECT_0;
}

// ---- the way to the taskbar's frame

struct Watcher : winrt::implements<Watcher, IVisualTreeServiceCallback2, winrt::non_agile> {
    winrt::com_ptr<IXamlDiagnostics> xaml;

    HRESULT STDMETHODCALLTYPE OnVisualTreeChange(ParentChildRelation, VisualElement element, VisualMutationType change) override try {
        if (change == Add && !g_leaving && element.Type && !wcscmp(element.Type, L"Taskbar.TaskbarFrame")) {
            winrt::Windows::Foundation::IInspectable object;
            winrt::check_hresult(xaml->GetIInspectableFromHandle(element.Handle, (::IInspectable**)winrt::put_abi(object)));
            if (auto frame = object.try_as<FrameworkElement>()) {
                AddFrame(frame);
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

winrt::com_ptr<Watcher> g_watcher;
HANDLE g_connected;

// {5B1F2A64-0D4E-4B0B-9C39-6A5C7C0F6E22}
constexpr CLSID CLSID_Site = {0x5b1f2a64, 0x0d4e, 0x4b0b, {0x9c, 0x39, 0x6a, 0x5c, 0x7c, 0x0f, 0x6e, 0x22}};

struct Site : winrt::implements<Site, IObjectWithSite, winrt::non_agile> {
    winrt::com_ptr<IUnknown> site;

    HRESULT STDMETHODCALLTYPE SetSite(IUnknown* value) override try {
        site.copy_from(value);
        if (site && !g_watcher) {
            // Windows loaded this file once more to get here.
            FreeLibrary(g_self);
            auto watcher = winrt::make_self<Watcher>();
            watcher->xaml = site.as<IXamlDiagnostics>();
            g_watcher = watcher;
            SetEvent(g_connected);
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

bool Connect() {
    HMODULE xaml = LoadLibraryExW(L"Windows.UI.Xaml.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
    auto init = xaml ? (decltype(&InitializeXamlDiagnosticsEx))GetProcAddress(xaml, "InitializeXamlDiagnosticsEx") : nullptr;
    WCHAR self[MAX_PATH];
    GetModuleFileNameW(g_self, self, ARRAYSIZE(self));
    // The name of a connection that nobody uses yet has to be found by trying.
    HRESULT hr = E_FAIL;
    for (int i = 1; init && i < 1000; i++) {
        WCHAR name[64];
        swprintf_s(name, L"VisualDiagConnection%d", i);
        hr = init(name, GetCurrentProcessId(), L"", self, CLSID_Site, nullptr);
        if (hr != HRESULT_FROM_WIN32(ERROR_NOT_FOUND)) {
            break;
        }
    }
    return SUCCEEDED(hr) && WaitForSingleObject(g_connected, 5000) == WAIT_OBJECT_0;
}

int Taskbars() {
    int count = 0;
    EnumWindows(
        [](HWND window, LPARAM count) -> BOOL {
            DWORD process;
            WCHAR name[32];
            if (GetWindowThreadProcessId(window, &process) && process == GetCurrentProcessId() && GetClassNameW(window, name, ARRAYSIZE(name)) &&
                (!wcscmp(name, L"Shell_TrayWnd") || !wcscmp(name, L"Shell_SecondaryTrayWnd"))) {
                ++*(int*)count;
            }
            return TRUE;
        },
        (LPARAM)&count);
    return count;
}

// The messages about the tree only run while a taskbar is missing: each
// element that Windows tells about stays in memory.
void FindFrames() {
    if (g_leaving) {
        return;
    }
    if (g_queue) {
        OnTaskbar(LookAll);
    }
    int there = Taskbars();
    if (!there || g_frameCount >= there || (!g_watcher && !Connect())) {
        return;
    }
    auto service = g_watcher->xaml.as<IVisualTreeService3>();
    if (SUCCEEDED(service->AdviseVisualTreeChange(g_watcher.get()))) {
        for (int i = 0; i < 20 && g_frameCount < there && !g_leaving; i++) {
            Sleep(100);
        }
        service->UnadviseVisualTreeChange(g_watcher.get());
    }
}

LRESULT CALLBACK WindowProc(HWND window, UINT message, WPARAM wParam, LPARAM lParam) {
    static int turns;
    switch (message) {
        // Another screen, or taskbars on all of them.
        case WM_DISPLAYCHANGE:
        case WM_SETTINGCHANGE:
            turns = 3;
            SetTimer(window, 1, 2000, nullptr);
            return 0;
        case WM_TIMER:
            if (g_frameCount < Taskbars() || turns > 0) {
                FindFrames();
            }
            if (--turns <= 0) {
                KillTimer(window, 1);
            }
            return 0;
        case WM_DESTROY:
            PostQuitMessage(0);
            return 0;
    }
    return DefWindowProcW(window, message, wParam, lParam);
}

DWORD WINAPI Start(LPVOID) {
    winrt::init_apartment();
    try {
        ReadSettings();
        // At sign-in the taskbar takes a while.
        for (int i = 0; i < 120 && !g_leaving; i++) {
            FindFrames();
            int there = Taskbars();
            if (there && g_frameCount >= there) {
                break;
            }
            Sleep(500);
        }
        GB_Status = g_frameCount ? 1 : 2;
        WNDCLASSW type{};
        type.lpfnWndProc = WindowProc;
        type.hInstance = g_self;
        type.lpszClassName = L"GlassBar.Logo";
        RegisterClassW(&type);
        g_window = CreateWindowExW(WS_EX_TOOLWINDOW, type.lpszClassName, nullptr, WS_POPUP, 0, 0, 0, 0, nullptr, nullptr, g_self, nullptr);
        MSG message;
        while (!g_leaving && GetMessageW(&message, nullptr, 0, 0) > 0) {
            DispatchMessageW(&message);
        }
        if (IsWindow(g_window)) {
            DestroyWindow(g_window);
        }
        UnregisterClassW(type.lpszClassName, g_self);
    } catch (...) {
        GB_Status = 2;
    }
    winrt::uninit_apartment();
    return 0;
}

}  // namespace

// Started from FlixDesk.exe with CreateRemoteThread. 1: the settings changed,
// 2: undo everything and leave the process.
extern "C" __declspec(dllexport) DWORD WINAPI GB_Command(LPVOID command) {
    if ((ULONG_PTR)command == 1) {
        ReadSettings();
        OnTaskbar([] {
            RestoreAll();
            LookAll();
        });
        return 0;
    }
    if (g_leaving.exchange(true)) {
        return 0;
    }
    if (g_window) {
        PostMessageW(g_window, WM_CLOSE, 0, 0);
    }
    WaitForSingleObject(g_thread, INFINITE);
    CloseHandle(g_thread);
    if (!OnTaskbar(Leave)) {
        return 1;  // The taskbar doesn't answer: this file has to stay.
    }
    g_queue = nullptr;
    // The taskbar's thread may still be on its way out of the last message.
    g_watcher.detach();
    CloseHandle(g_connected);
    GB_Status = 3;
    Sleep(700);
    FreeLibraryAndExitThread(g_self, 0);
}

STDAPI DllGetClassObject(REFCLSID id, REFIID riid, LPVOID* out) {
    *out = nullptr;
    return id == CLSID_Site ? (HRESULT)winrt::make<Factory>().as(riid, out) : CLASS_E_CLASSNOTAVAILABLE;
}

STDAPI DllCanUnloadNow() {
    return S_FALSE;
}

BOOL WINAPI DllMain(HINSTANCE self, DWORD reason, LPVOID) {
    if (reason == DLL_PROCESS_ATTACH) {
        g_self = self;
        DisableThreadLibraryCalls(self);
        g_connected = CreateEventW(nullptr, TRUE, FALSE, nullptr);
        g_thread = CreateThread(nullptr, 0, Start, nullptr, 0, nullptr);
    }
    return TRUE;
}
