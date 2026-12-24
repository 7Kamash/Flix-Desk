// Flix Desk: the Start button's logo and the magnifying glass of the search
// button in colors of one's own. Their drawings stay Windows' own, with all
// that moves in them: only the brushes are exchanged, and put back at the end.
// And the programs in the middle of the taskbar, while these two stay in the
// corner; and by the clock everything in one line, without a second battery.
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
#include <winrt/Windows.UI.Text.h>
#include <winrt/Windows.UI.Xaml.h>
#include <winrt/Windows.UI.Xaml.Automation.h>
#include <winrt/Windows.UI.Xaml.Automation.Peers.h>
#include <winrt/Windows.UI.Xaml.Controls.h>
#include <winrt/Windows.UI.Xaml.Hosting.h>
#include <winrt/Windows.UI.Xaml.Input.h>
#include <winrt/Windows.UI.Xaml.Markup.h>
#include <winrt/Windows.UI.Xaml.Media.h>
#include <winrt/Windows.UI.Xaml.Media.Animation.h>
#include <winrt/Windows.UI.Xaml.Shapes.h>

#include <MinHook.h>

#include <algorithm>
#include <atomic>
#include <climits>
#include <cmath>
#include <limits>
#include <optional>
#include <string>
#include <string_view>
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
std::atomic<bool> g_center;        // the programs in the middle
std::atomic<bool> g_tidy;          // the clock and the icons next to it in one line
std::atomic<bool> g_switches;      // with the sign of the control center
std::atomic<bool> g_battery;       // Windows' own battery is hidden: ours says the same
std::atomic<bool> g_drawn;         // Wi-Fi and sound are drawings of our own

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
    g_center = ("\n" + text).find("\ncenter=1") != std::string::npos;
    g_tidy = ("\n" + text).find("\ntidy=1") != std::string::npos;
    g_switches = ("\n" + text).find("\nswitches=1") != std::string::npos;
    g_battery = ("\n" + text).find("\nbattery=hide") != std::string::npos;
    g_drawn = ("\n" + text).find("\nicons=1") != std::string::npos;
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
    // The row of buttons, and how far the programs in it are moved.
    winrt::weak_ref<FrameworkElement> row, tray;
    wux::Media::TranslateTransform shift{nullptr};
    wux::Media::Animation::Storyboard slide{nullptr};
    double moved = 0, end = 0;
    // The button before the programs keeps so much room behind it (`push`), and
    // what its margin was. `gap` is what Windows leaves there by itself.
    winrt::weak_ref<FrameworkElement> before;
    winrt::Windows::Foundation::IInspectable margin{nullptr};
    wux::Thickness was{};
    double push = 0, gap = 0, wide = 0;
    // Since when the programs are not where they should be, and after how many
    // of them there was no room any more.
    ULONGLONG wrong = 0;
    size_t tight = 0;
    // This Windows takes no notice of the margin.
    bool drawn = false;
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

// ---- the programs in the middle

FrameworkElement Child(FrameworkElement const& parent, PCWSTR name, int depth) {
    int count = VisualTreeHelper::GetChildrenCount(parent);
    for (int i = 0; i < count; i++) {
        auto child = VisualTreeHelper::GetChild(parent, i).try_as<FrameworkElement>();
        if (!child) {
            continue;
        }
        if (child.Name() == name) {
            return child;
        }
        if (depth) {
            if (auto inside = Child(child, name, depth - 1)) {
                return inside;
            }
        }
    }
    return nullptr;
}

FrameworkElement OfType(FrameworkElement const& parent, std::wstring_view type, int depth) {
    int count = VisualTreeHelper::GetChildrenCount(parent);
    for (int i = 0; i < count; i++) {
        auto child = VisualTreeHelper::GetChild(parent, i).try_as<FrameworkElement>();
        if (!child) {
            continue;
        }
        if (winrt::get_class_name(child) == type) {
            return child;
        }
        if (depth) {
            if (auto inside = OfType(child, type, depth - 1)) {
                return inside;
            }
        }
    }
    return nullptr;
}

bool Program(FrameworkElement const& button) {
    std::wstring_view type = winrt::get_class_name(button);
    return type == L"Taskbar.TaskListButton" || type.find(L"Overflow") != type.npos;
}

// ---- where the menu of a program opens

// Windows knows the places of the programs from its own layout, in which they
// are on the left, and opens the menu of a right click there. It has to come as
// much further to the right as they are drawn. In pixels, one for each taskbar;
// `end` is where the last program ends in Windows' own layout.
struct Shift {
    int width, by, end;
    // Windows should know about it by itself.
    bool known;
    bool operator==(Shift const&) const = default;
};
SRWLOCK g_shiftLock = SRWLOCK_INIT;
std::vector<Shift> g_shifts;

int ShiftAt(POINT at) {
    MONITORINFO screen{sizeof(screen)};
    if (!g_center || !GetMonitorInfoW(MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST), &screen)) {
        return 0;
    }
    int width = screen.rcMonitor.right - screen.rcMonitor.left, by = 0, best = INT_MAX;
    POINT mouse{};
    GetCursorPos(&mouse);
    AcquireSRWLockShared(&g_shiftLock);
    for (auto const& shift : g_shifts) {
        // Two screens as wide as each other: the one that brings it to the mouse.
        int away = std::abs(at.x + shift.by - (int)mouse.x);
        if (shift.known && (away > 100 || std::abs(at.x - (int)mouse.x) < shift.by / 2)) {
            continue;
        }
        // What lies behind all programs has already been moved.
        if (std::abs(shift.width - width) <= 2 && at.x - screen.rcMonitor.left <= shift.end && away < best) {
            best = away;
            by = shift.by;
        }
    }
    ReleaseSRWLockShared(&g_shiftLock);
    return by;
}

constexpr char kMenuPlace[] =
    "protected: long __cdecl CTaskListWnd::_ComputeJumpViewPosition(struct ITaskBtnGroup *,int,struct Windows::Foundation::Point &,"
    "enum Windows::UI::Xaml::HorizontalAlignment &,enum Windows::UI::Xaml::VerticalAlignment &)const ";
using MenuPlace_t = HRESULT(WINAPI*)(void* list, void* group, int item, winrt::Windows::Foundation::Point* place, int* across, int* down);
MenuPlace_t g_menuPlace;
void* g_menuTarget;

HRESULT WINAPI MenuPlace(void* list, void* group, int item, winrt::Windows::Foundation::Point* place, int* across, int* down) {
    HRESULT result = g_menuPlace(list, group, item, place, across, down);
    // Its middle above the middle of the button, as it is with a taskbar below or above.
    if (SUCCEEDED(result) && place && across && *across == (int)wux::HorizontalAlignment::Center) {
        place->X += ShiftAt({(LONG)place->X, (LONG)place->Y});
    }
    return result;
}

// Where a function of Windows is, from the file that Flix Desk has made of
// Microsoft's symbols for exactly this build (src/symbols.rs).
void* Find(HMODULE module, std::string_view name) {
    auto base = (BYTE const*)module;
    auto header = (IMAGE_NT_HEADERS const*)(base + ((IMAGE_DOS_HEADER const*)base)->e_lfanew);
    auto const& directory = header->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_DEBUG];
    auto entry = (IMAGE_DEBUG_DIRECTORY const*)(base + directory.VirtualAddress);
    WCHAR id[64] = {};
    for (DWORD i = 0; i < directory.Size / sizeof(*entry) && !*id; i++) {
        struct CodeView {
            DWORD signature;
            GUID guid;
            DWORD age;
        };
        auto info = (CodeView const*)(base + entry[i].AddressOfRawData);
        if (entry[i].Type == IMAGE_DEBUG_TYPE_CODEVIEW && entry[i].AddressOfRawData && info->signature == 'SDSR') {
            GUID const& g = info->guid;
            swprintf_s(id, L"%08X%04X%04X%02X%02X%02X%02X%02X%02X%02X%02X%X", (unsigned)g.Data1, g.Data2, g.Data3, g.Data4[0], g.Data4[1], g.Data4[2],
                       g.Data4[3], g.Data4[4], g.Data4[5], g.Data4[6], g.Data4[7], (unsigned)info->age);
        }
    }
    HANDLE file = CreateFileW(Beside((L"symbols\\" + std::wstring(id) + L".txt").c_str()).c_str(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, nullptr, OPEN_EXISTING, 0, nullptr);
    if (!*id || file == INVALID_HANDLE_VALUE) {
        return nullptr;
    }
    std::string text((std::min)(GetFileSize(file, nullptr), (DWORD)1 << 20), 0);
    DWORD size = 0;
    bool read = ReadFile(file, text.data(), (DWORD)text.size(), &size, nullptr);
    CloseHandle(file);
    text.resize(read ? size : 0);
    // "offset<TAB>name" in each line.
    size_t at = text.find("\t" + std::string(name) + "\n");
    if (at == text.npos) {
        return nullptr;
    }
    size_t line = text.rfind('\n', at);
    DWORD offset = strtoul(text.c_str() + (line == text.npos ? 0 : line + 1), nullptr, 16);
    return offset && offset < header->OptionalHeader.SizeOfImage ? (void*)(base + offset) : nullptr;
}

// False if it has to be tried again: the symbols come from the internet after
// Windows was updated.
bool HookMenu() {
    if (g_menuTarget) {
        return true;
    }
    HMODULE taskbar = GetModuleHandleW(L"taskbar.dll");
    void* target = taskbar ? Find(taskbar, kMenuPlace) : nullptr;
    if (!target) {
        return false;
    }
    if (MH_Initialize() == MH_OK) {
        if (MH_CreateHook(target, (void*)MenuPlace, (void**)&g_menuPlace) == MH_OK && MH_EnableHook(target) == MH_OK) {
            g_menuTarget = target;
        } else {
            MH_Uninitialize();
        }
    }
    return true;
}

void UnhookMenu() {
    if (g_menuTarget) {
        MH_DisableHook(g_menuTarget);
        MH_Uninitialize();
        g_menuTarget = nullptr;
    }
}

void Soon();

// How far the programs of all taskbars are drawn to the right just now.
void NoteShifts() {
    std::vector<Shift> now;
    for (auto const& frame : g_frames) {
        auto element = frame.element.get();
        auto root = element ? element.XamlRoot() : nullptr;
        if (root && (frame.shift || frame.push > 0)) {
            double dots = root.RasterizationScale(), by = frame.shift ? frame.moved : frame.push, end = frame.shift ? frame.end : frame.end - by;
            now.push_back({(int)std::lround(element.ActualWidth() * dots), (int)std::lround(by * dots), (int)std::lround(end * dots), !frame.shift});
        }
    }
    AcquireSRWLockExclusive(&g_shiftLock);
    g_shifts = std::move(now);
    ReleaseSRWLockExclusive(&g_shiftLock);
}

void Unpush(Frame& frame) {
    if (auto before = frame.before.get()) {
        if (frame.margin == wux::DependencyProperty::UnsetValue()) {
            before.ClearValue(FrameworkElement::MarginProperty());
        } else {
            before.Margin(frame.was);
        }
    }
    frame.before = nullptr;
    frame.margin = nullptr;
    frame.push = 0;
    frame.wrong = 0;
}

// The programs in the middle by Windows' own layout: the button before them
// keeps the room free. So Windows knows where they are, and they can be
// dragged to another place. False if this Windows can't do it.
bool Push(Frame& frame, std::vector<FrameworkElement> const& programs, std::vector<FrameworkElement> const& others, double left, double width, double end, double dots) {
    if (frame.drawn || programs.empty()) {
        return !frame.drawn;
    }
    FrameworkElement before{nullptr};
    double edge = -1;
    for (auto const& button : others) {
        double from = button.ActualOffset().x, to = from + button.ActualWidth();
        if (from < left && to > edge) {
            before = button;
            edge = to;
        }
    }
    if (!before) {
        return false;
    }
    if (frame.before.get() != before) {
        bool pushed = frame.push > 0;
        Unpush(frame);
        if (pushed) {
            // Windows has to put everything back first.
            Soon();
            return true;
        }
        frame.before = before;
        frame.margin = before.ReadLocalValue(FrameworkElement::MarginProperty());
        frame.was = before.Margin();
        frame.gap = (std::max)(0., left - edge);
        frame.wide = before.ActualWidth();
    }
    bool pressed = GetAsyncKeyState(VK_LBUTTON) < 0;
    if (frame.push > 0) {
        bool right = std::fabs(left - edge - frame.gap - frame.push) <= 3 && before.ActualWidth() > frame.wide / 2;
        if (right || pressed) {
            frame.wrong = 0;
        } else {
            ULONGLONG now = GetTickCount64();
            if (!frame.wrong) {
                frame.wrong = now;
            } else if (now - frame.wrong > 1500) {
                Unpush(frame);
                frame.drawn = true;
                Soon();
                return true;
            }
            Soon();
            return true;
        }
    }
    // While one is dragged nothing gets out of the way of it but what Windows moves.
    if (pressed && frame.push > 0) {
        Soon();
        return true;
    }
    double all = 0;
    bool more = false;
    for (auto const& button : programs) {
        all += button.ActualWidth();
        more = more || winrt::get_class_name(button) != L"Taskbar.TaskListButton";
    }
    double from = edge + frame.gap, to = (std::max)(0., (std::min)((width - all) / 2 - from, end - from - all - 8));
    if (more && frame.push > 0) {
        // Too many for the room: Windows gets all of it, until there are fewer.
        frame.tight = programs.size();
        to = 0;
    } else if (frame.tight) {
        if (more || programs.size() >= frame.tight) {
            to = 0;
        } else {
            frame.tight = 0;
        }
    }
    to = std::round(to * dots) / dots;
    if (std::fabs(to - frame.push) >= .5) {
        auto margin = frame.was;
        margin.Right += to;
        before.Margin(margin);
        frame.push = to;
        NoteShifts();
        Soon();
    }
    return true;
}

void Decenter(Frame& frame) {
    Unpush(frame);
    if (!frame.shift) {
        return;
    }
    frame.slide.Stop();
    if (auto row = frame.row.get()) {
        int count = VisualTreeHelper::GetChildrenCount(row);
        for (int i = 0; i < count; i++) {
            auto button = VisualTreeHelper::GetChild(row, i).try_as<FrameworkElement>();
            if (button && button.RenderTransform() == frame.shift) {
                button.ClearValue(wux::UIElement::RenderTransformProperty());
            }
        }
    }
    frame.shift = nullptr;
    frame.slide = nullptr;
    frame.moved = 0;
}

// Windows has everything on the left. Where the room before the programs can't
// be made larger they are only drawn further to the right, all of them by as
// much: Windows' own layout stays.
void Center(Frame& frame) {
    auto element = frame.element.get();
    if (!element) {
        return;
    }
    if (!g_center) {
        Decenter(frame);
        return;
    }
    auto row = frame.row.get();
    if (!row) {
        row = Child(element, L"TaskbarFrameRepeater", 5);
        if (!row) {
            return;
        }
        Decenter(frame);
        frame.row = row;
    }
    double left = 1e9, right = -1, width = element.ActualWidth(), end = width;
    std::vector<FrameworkElement> programs, others;
    int count = VisualTreeHelper::GetChildrenCount(row);
    for (int i = 0; i < count; i++) {
        auto button = VisualTreeHelper::GetChild(row, i).try_as<FrameworkElement>();
        // The ones that are kept for later are far outside.
        if (!button || button.ActualOffset().x < -500) {
            continue;
        }
        double from = button.ActualOffset().x, to = from + button.ActualWidth();
        if (Program(button)) {
            left = (std::min)(left, from);
            right = (std::max)(right, to);
            programs.push_back(button);
        } else {
            others.push_back(button);
        }
    }
    // What is by the clock is in the same row, or next to it in older Windows.
    if (auto beside = OfType(element, L"SystemTray.SystemTrayFrame", 1)) {
        if (auto icons = Child(beside, L"SystemTrayFrameGrid", 2)) {
            end = icons.TransformToVisual(element).TransformPoint({0, 0}).X;
        }
    }
    for (auto const& button : others) {
        double from = button.ActualOffset().x;
        if (from >= right) {
            end = (std::min)(end, from);
        }
    }
    auto island = element.XamlRoot();
    if (Push(frame, programs, others, left, width, end, island ? island.RasterizationScale() : 1)) {
        if (std::fabs(right - frame.end) >= .5) {
            frame.end = right;
            NoteShifts();
        }
        return;
    }
    double to = 0;
    if (right > left && width > 0) {
        to = (std::max)(0., (std::min)((width - right + left) / 2 - left, end - right - 8));
        auto root = element.XamlRoot();
        double dots = root ? root.RasterizationScale() : 1;
        to = std::round(to * dots) / dots;
    }
    bool first = !frame.shift;
    if (first) {
        frame.shift = wux::Media::TranslateTransform();
        frame.slide = wux::Media::Animation::Storyboard();
        frame.moved = to;
        frame.shift.X(to);
    }
    for (auto const& button : programs) {
        if (button.RenderTransform() != frame.shift) {
            button.RenderTransform(frame.shift);
        }
    }
    bool more = std::fabs(right - frame.end) >= .5;
    frame.end = right;
    if (std::fabs(to - frame.moved) < .01) {
        if (first || more) {
            NoteShifts();
        }
        return;
    }
    double from = frame.shift.X();
    frame.slide.Stop();
    frame.shift.X(to);
    wux::Media::Animation::DoubleAnimation move;
    move.From(from);
    move.To(to);
    move.Duration(wux::DurationHelper::FromTimeSpan(std::chrono::milliseconds(180)));
    wux::Media::Animation::CubicEase ease;
    ease.EasingMode(wux::Media::Animation::EasingMode::EaseOut);
    move.EasingFunction(ease);
    wux::Media::Animation::Storyboard::SetTarget(move, frame.shift);
    wux::Media::Animation::Storyboard::SetTargetProperty(move, L"X");
    auto slide = wux::Media::Animation::Storyboard();
    slide.Children().Append(move);
    slide.Begin();
    frame.slide = slide;
    frame.moved = to;
    NoteShifts();
}

void CenterOf(winrt::weak_ref<FrameworkElement> const& which) {
    auto element = which.get();
    for (auto& frame : g_frames) {
        if (element && frame.element.get() == element) {
            try {
                Center(frame);
            } catch (...) {
            }
            return;
        }
    }
}

// ---- the corner by the clock

struct Change {
    winrt::weak_ref<wux::DependencyObject> element;
    wux::DependencyProperty property{nullptr};
    winrt::Windows::Foundation::IInspectable before{nullptr};
};

struct Clock {
    winrt::weak_ref<wux::Controls::TextBlock> time, date, own;
    winrt::weak_ref<wux::Controls::Panel> panel;
    int64_t token = 0;
};

struct Sign {
    winrt::weak_ref<wux::Controls::Panel> panel;
    winrt::weak_ref<wux::Controls::Grid> drawing;
};

struct Mark {
    winrt::weak_ref<wux::Controls::TextBlock> letter;
    winrt::weak_ref<FrameworkElement> theirs;
    winrt::weak_ref<wux::Controls::Panel> panel;
    winrt::weak_ref<wux::Controls::Canvas> drawing;
    winrt::Windows::Foundation::IInspectable before{nullptr};
    int64_t token = 0;
    int shown = -1;
};

std::vector<Mark> g_marks;
std::vector<Change> g_changes;
std::vector<Clock> g_clocks;
std::vector<Sign> g_signs;

// Once for each element; what was there comes back at the end.
void Set(wux::DependencyObject const& element, wux::DependencyProperty const& property, winrt::Windows::Foundation::IInspectable const& value) {
    for (auto const& change : g_changes) {
        if (change.property == property && change.element.get() == element) {
            return;
        }
    }
    g_changes.push_back({element, property, element.ReadLocalValue(property)});
    element.SetValue(property, value);
}

// "Wed 23 Dec  03:21", in the language and with the hours Windows has.
std::wstring Now(std::wstring_view windows) {
    FILETIME now;
    GetSystemTimeAsFileTime(&now);
    // Never a minute behind because Windows told a moment too early.
    ULARGE_INTEGER ticks{{now.dwLowDateTime, now.dwHighDateTime}};
    ticks.QuadPart += 5000000;
    now = {ticks.LowPart, ticks.HighPart};
    SYSTEMTIME utc, local;
    FileTimeToSystemTime(&now, &utc);
    SystemTimeToTzSpecificLocalTime(nullptr, &utc, &local);
    WCHAR format[80]{}, date[80]{}, time[80]{};
    GetLocaleInfoEx(LOCALE_NAME_USER_DEFAULT, LOCALE_SSHORTTIME, format, ARRAYSIZE(format));
    bool all = wcschr(format, L'H');
    bool seconds = std::count_if(windows.begin(), windows.end(), [](wchar_t c) { return c == L':' || c == 0x2236; }) > 1;
    std::wstring pattern = all ? L"HH'\x2236'mm" : L"hh'\x2236'mm";
    if (seconds) {
        pattern += L"'\x2236'ss";
    }
    GetDateFormatEx(LOCALE_NAME_USER_DEFAULT, 0, &local, L"ddd d MMM", date, ARRAYSIZE(date), nullptr);
    GetTimeFormatEx(LOCALE_NAME_USER_DEFAULT, 0, &local, pattern.c_str(), time, ARRAYSIZE(time));
    return std::wstring(date) + L"\x2002\x2002" + time;
}

void Tell(Clock const& clock) {
    auto time = clock.time.get();
    auto own = clock.own.get();
    if (time && own) {
        auto text = Now(time.Text());
        if (own.Text() != text) {
            own.Text(text);
        }
    }
}

void OneLine(wux::Controls::Panel const& panel) {
    auto time = Child(panel, L"TimeInnerTextBlock", 0).try_as<wux::Controls::TextBlock>();
    auto date = Child(panel, L"DateInnerTextBlock", 0).try_as<wux::Controls::TextBlock>();
    if (!time || !date) {
        return;
    }
    auto known = std::find_if(g_clocks.begin(), g_clocks.end(), [&](Clock const& clock) { return clock.panel.get() == panel; });
    if (known == g_clocks.end()) {
        wux::Controls::TextBlock own;
        own.FontFamily(time.FontFamily());
        own.FontSize(14);
        own.FontWeight({600});
        own.VerticalAlignment(wux::VerticalAlignment::Center);
        own.IsHitTestVisible(false);
        wux::Automation::AutomationProperties::SetAccessibilityView(own, wux::Automation::Peers::AccessibilityView::Raw);
        Clock clock{time, date, own, panel};
        clock.token = time.RegisterPropertyChangedCallback(wux::Controls::TextBlock::TextProperty(), [which = winrt::make_weak(panel)](auto const&, auto const&) {
            for (auto const& clock : g_clocks) {
                if (clock.panel.get() == which.get()) {
                    try {
                        Tell(clock);
                    } catch (...) {
                    }
                }
            }
        });
        g_clocks.push_back(clock);
        known = g_clocks.end() - 1;
        Tell(*known);
        // Windows decides on its own whether they are visible.
        for (auto const& text : {time, date}) {
            Set(text, wux::UIElement::OpacityProperty(), winrt::box_value(0.));
            Set(text, FrameworkElement::MaxWidthProperty(), winrt::box_value(0.));
            Set(text, FrameworkElement::MaxHeightProperty(), winrt::box_value(0.));
        }
        panel.Children().Append(own);
    }
    if (auto own = known->own.get()) {
        if (own.Foreground() != time.Foreground()) {
            own.Foreground(time.Foreground());
        }
    }
}

// Two switches, next to Windows' own icons in the button that opens the
// control center.
void Switches(FrameworkElement const& button, FrameworkElement const& icons) {
    auto panel = VisualTreeHelper::GetChildrenCount(button) ? VisualTreeHelper::GetChild(button, 0).try_as<wux::Controls::Panel>() : nullptr;
    auto stack = icons.try_as<wux::Controls::StackPanel>();
    if (!panel || !stack) {
        return;
    }
    auto known = std::find_if(g_signs.begin(), g_signs.end(), [&](Sign const& sign) { return sign.panel.get() == panel; });
    if (known == g_signs.end()) {
        auto drawing = wux::Markup::XamlReader::Load(LR"(<Grid xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"
            Width="32" HorizontalAlignment="Right" IsHitTestVisible="False"><Canvas Width="16" Height="16" VerticalAlignment="Center">
            <Path StrokeThickness="1.15" Data="M3.5,1 H12.5 A3,3 0 0 1 12.5,7 H3.5 A3,3 0 0 1 3.5,1 Z M3.5,9 H12.5 A3,3 0 0 1 12.5,15 H3.5 A3,3 0 0 1 3.5,9 Z"/>
            <Path Data="M3.6,2.5 A1.5,1.5 0 0 1 3.6,5.5 A1.5,1.5 0 0 1 3.6,2.5 Z M12.4,10.5 A1.5,1.5 0 0 1 12.4,13.5 A1.5,1.5 0 0 1 12.4,10.5 Z"/>
            </Canvas></Grid>)").as<wux::Controls::Grid>();
        panel.Children().Append(drawing);
        g_signs.push_back({panel, drawing});
        known = g_signs.end() - 1;
    }
    auto drawing = known->drawing.get();
    auto letter = Child(icons, L"InnerTextBlock", 12).try_as<wux::Controls::TextBlock>();
    if (drawing && letter) {
        auto parts = drawing.Children().GetAt(0).as<wux::Controls::Canvas>().Children();
        auto line = parts.GetAt(0).as<wux::Shapes::Path>(), knobs = parts.GetAt(1).as<wux::Shapes::Path>();
        if (line.Stroke() != letter.Foreground()) {
            line.Stroke(letter.Foreground());
            knobs.Fill(letter.Foreground());
        }
    }
}

// The battery is a drawing of its own in newer Windows, before that it is a
// letter of the font with Windows' symbols.
bool Battery(FrameworkElement const& icon) {
    if (OfType(icon, L"SystemTray.BatteryIconContent", 6)) {
        return true;
    }
    auto letter = Child(icon, L"InnerTextBlock", 10).try_as<wux::Controls::TextBlock>();
    winrt::hstring text = letter ? letter.Text() : winrt::hstring();
    if (text.size() != 1) {
        return false;
    }
    // Filling, charging and saving, lying and standing.
    static const WCHAR ranges[][2] = {{0xE83E, 0xE83F}, {0xE850, 0xE86B}, {0xE996, 0xE996}, {0xEA93, 0xEA95}, {0xEBA0, 0xEBC0}, {0xEC02, 0xEC02}, {0xF5F2, 0xF608}};
    return std::any_of(std::begin(ranges), std::end(ranges), [&](auto const& range) { return text[0] >= range[0] && text[0] <= range[1]; });
}

void HideBattery(FrameworkElement const& icons) {
    for (int i = VisualTreeHelper::GetChildrenCount(icons) - 1; i >= 0; i--) {
        auto place = VisualTreeHelper::GetChild(icons, i).as<FrameworkElement>();
        auto known = std::find_if(g_changes.begin(), g_changes.end(), [&](Change const& change) {
            return change.property == wux::UIElement::VisibilityProperty() && change.element.get() == place;
        });
        if (Battery(place)) {
            Set(place, wux::UIElement::VisibilityProperty(), winrt::box_value(wux::Visibility::Collapsed));
            if (place.Visibility() != wux::Visibility::Collapsed) {
                place.Visibility(wux::Visibility::Collapsed);
            }
        } else if (known != g_changes.end()) {
            // Windows has put another icon in its place.
            place.ClearValue(wux::UIElement::VisibilityProperty());
            g_changes.erase(known);
        }
    }
}

// What a letter of the font with Windows' symbols says: 0x10 and the arcs of
// Wi-Fi, 0x20 and the waves of the sound, 0x2F for no sound. Windows' own stay
// for all else (0), as for a cable, or for Wi-Fi without internet.
int Meaning(std::wstring_view text) {
    if (text.size() != 1) {
        return 0;
    }
    switch (text[0]) {
        // The first of each pair is the one of newer Windows (NetworkIcon.dll).
        case 0xEC3F:
        case 0xE701:
            return 0x13;
        case 0xEC3E:
        case 0xE874:
            return 0x12;
        case 0xEC3D:
        case 0xE873:
        case 0xEC3C:
        case 0xE872:
            return 0x11;
        case 0xE995:
        case 0xE767:
            return 0x23;
        case 0xE994:
            return 0x22;
        case 0xE993:
            return 0x21;
        case 0xE992:
            return 0x20;
        case 0xE74F:
            return 0x2F;
    }
    return 0;
}

void Show(Mark& mark) {
    auto letter = mark.letter.get();
    auto theirs = mark.theirs.get();
    auto drawing = mark.drawing.get();
    if (!letter || !theirs || !drawing) {
        return;
    }
    auto parts = drawing.Children();
    int now = Meaning(letter.Text());
    if (now != mark.shown) {
        mark.shown = now;
        bool wifi = now & 0x10, off = now == 0x2F, sound = (now & 0x20) && !off;
        for (int i = 0; i < 9; i++) {
            // Three arcs, the loudspeaker, its three waves, then the one that
            // is off with the line across.
            bool there = i < 3 ? wifi : i < 7 ? sound : off;
            int step = i < 3 ? i : i > 3 && i < 7 ? i - 4 : -1;
            parts.GetAt(i).Visibility(there ? wux::Visibility::Visible : wux::Visibility::Collapsed);
            parts.GetAt(i).Opacity(step < (now & 0xF) ? 1 : .3);
        }
        if (now) {
            theirs.Opacity(0);
        } else if (mark.before == wux::DependencyProperty::UnsetValue()) {
            theirs.ClearValue(wux::UIElement::OpacityProperty());
        } else {
            theirs.SetValue(wux::UIElement::OpacityProperty(), mark.before);
        }
    }
    auto color = letter.Foreground();
    if (parts.GetAt(0).as<wux::Shapes::Path>().Stroke() != color) {
        for (int i = 0; i < 9; i++) {
            auto part = parts.GetAt(i).as<wux::Shapes::Path>();
            part.Stroke(color);
            if (i < 4 || i == 7) {
                part.Fill(color);
            }
        }
    }
}

void Remove(Mark const& mark) {
    try {
        if (auto letter = mark.letter.get()) {
            letter.UnregisterPropertyChangedCallback(wux::Controls::TextBlock::TextProperty(), mark.token);
        }
        auto panel = mark.panel.get();
        auto drawing = mark.drawing.get();
        uint32_t at;
        if (panel && drawing && panel.Children().IndexOf(drawing, at)) {
            panel.Children().RemoveAt(at);
        }
        if (auto theirs = mark.theirs.get()) {
            if (mark.before == wux::DependencyProperty::UnsetValue()) {
                theirs.ClearValue(wux::UIElement::OpacityProperty());
            } else {
                theirs.SetValue(wux::UIElement::OpacityProperty(), mark.before);
            }
        }
    } catch (...) {
    }
}

// Windows takes an icon away, or puts another one in its place.
void Forget() {
    std::erase_if(g_marks, [](Mark const& mark) {
        auto theirs = mark.theirs.get();
        auto panel = mark.panel.get();
        if (theirs && panel && mark.letter.get() && mark.drawing.get() && VisualTreeHelper::GetParent(theirs) == panel) {
            return false;
        }
        Remove(mark);
        return true;
    });
}

// Our drawing over the letter that is in this place. The letter goes on
// telling how strong it is.
void Draw(wux::Controls::Panel const& panel) {
    for (auto const& child : panel.Children()) {
        auto theirs = child.try_as<FrameworkElement>();
        // One below and one above it carry the color of a warning.
        auto base = theirs ? Child(theirs, L"Base", 6) : nullptr;
        auto letter = base ? Child(base, L"InnerTextBlock", 4).try_as<wux::Controls::TextBlock>() : nullptr;
        if (!letter && theirs) {
            letter = Child(theirs, L"InnerTextBlock", 10).try_as<wux::Controls::TextBlock>();
        }
        if (!letter) {
            continue;
        }
        auto known = std::find_if(g_marks.begin(), g_marks.end(), [&](Mark const& mark) { return mark.letter.get() == letter; });
        if (known == g_marks.end()) {
            if (!Meaning(letter.Text())) {
                return;
            }
            auto drawing = wux::Markup::XamlReader::Load(LR"(<Canvas xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"
            Width="16" Height="16" HorizontalAlignment="Center" VerticalAlignment="Center" IsHitTestVisible="False">
            <Path StrokeThickness="0.6" StrokeLineJoin="Round" Data="M8 13.07L5.68 10.67A3.33 3.33 0 0 1 10.32 10.67z"/>
            <Path StrokeThickness="0.6" StrokeLineJoin="Round" Data="M4.48 9.42L3.04 7.94A7.13 7.13 0 0 1 12.96 7.94L11.52 9.42A5.07 5.07 0 0 0 4.48 9.42z"/>
            <Path StrokeThickness="0.6" StrokeLineJoin="Round" Data="M1.84 6.69L0.41 5.2A10.93 10.93 0 0 1 15.59 5.2L14.16 6.69A8.87 8.87 0 0 0 1.84 6.69z"/>
            <Path StrokeThickness="1.13" StrokeLineJoin="Round" Data="M1.27 6.2L3.47 6.2L6.6 3.47L6.6 12.53L3.47 9.8L1.27 9.8z"/>
            <Path StrokeThickness="1.4" StrokeStartLineCap="Round" StrokeEndLineCap="Round" Data="M8.65 5.88A3.6 3.6 0 0 1 8.65 10.12"/>
            <Path StrokeThickness="1.4" StrokeStartLineCap="Round" StrokeEndLineCap="Round" Data="M10.38 4.1A6.07 6.07 0 0 1 10.38 11.9"/>
            <Path StrokeThickness="1.4" StrokeStartLineCap="Round" StrokeEndLineCap="Round" Data="M12.07 2.29A8.53 8.53 0 0 1 12.07 13.71"/>
            <Path StrokeThickness="1.13" StrokeLineJoin="Round" Data="M7.81 5.67L10.33 3.47L10.33 8.2zM10.33 12.47L10.33 12.53L7.2 9.8L5 9.8L5 7.13z"/>
            <Path StrokeThickness="1.26" StrokeStartLineCap="Round" StrokeEndLineCap="Round" Data="M2.67 2.67L13.33 13.33"/>
            </Canvas>)").as<wux::Controls::Canvas>();
            Mark mark{letter, theirs, panel, drawing, theirs.ReadLocalValue(wux::UIElement::OpacityProperty())};
            mark.token = letter.RegisterPropertyChangedCallback(wux::Controls::TextBlock::TextProperty(), [which = winrt::make_weak(letter)](auto const&, auto const&) {
                for (auto& mark : g_marks) {
                    if (mark.letter.get() == which.get()) {
                        try {
                            Show(mark);
                        } catch (...) {
                        }
                    }
                }
            });
            panel.Children().Append(drawing);
            g_marks.push_back(mark);
            Show(g_marks.back());
        } else {
            Show(*known);
        }
        return;
    }
}

void Untidy() {
    for (auto const& mark : g_marks) {
        Remove(mark);
    }
    g_marks.clear();
    for (auto const& clock : g_clocks) {
        try {
            if (auto time = clock.time.get()) {
                time.UnregisterPropertyChangedCallback(wux::Controls::TextBlock::TextProperty(), clock.token);
            }
            auto panel = clock.panel.get();
            auto own = clock.own.get();
            uint32_t at;
            if (panel && own && panel.Children().IndexOf(own, at)) {
                panel.Children().RemoveAt(at);
            }
        } catch (...) {
        }
    }
    g_clocks.clear();
    for (auto const& sign : g_signs) {
        try {
            auto panel = sign.panel.get();
            auto drawing = sign.drawing.get();
            uint32_t at;
            if (panel && drawing && panel.Children().IndexOf(drawing, at)) {
                panel.Children().RemoveAt(at);
            }
        } catch (...) {
        }
    }
    g_signs.clear();
    for (auto const& change : g_changes) {
        try {
            if (auto element = change.element.get()) {
                if (change.before == wux::DependencyProperty::UnsetValue()) {
                    element.ClearValue(change.property);
                } else {
                    element.SetValue(change.property, change.before);
                }
            }
        } catch (...) {
        }
    }
    g_changes.clear();
}

void Tidy(Frame& frame) {
    auto tray = frame.tray.get();
    if (!tray) {
        auto element = frame.element.get();
        tray = element ? Child(element, L"SystemTrayFrameGrid", 6) : nullptr;
        if (!tray) {
            return;
        }
        frame.tray = tray;
    }
    auto button = Child(tray, L"ControlCenterButton", 1);
    auto icons = button ? OfType(button, L"Windows.UI.Xaml.Controls.StackPanel", 4) : nullptr;
    if (icons && g_battery) {
        HideBattery(icons);
    }
    if (icons && g_drawn) {
        for (int i = VisualTreeHelper::GetChildrenCount(icons) - 1; i >= 0; i--) {
            auto icon = OfType(VisualTreeHelper::GetChild(icons, i).as<FrameworkElement>(), L"SystemTray.IconView", 2);
            if (auto content = icon ? Child(icon, L"ContentGrid", 3).try_as<wux::Controls::Panel>() : nullptr) {
                Draw(content);
            }
        }
    }
    if (!g_tidy) {
        return;
    }
    if (auto panel = Child(tray, L"DateTimeStackPanel", 14).try_as<wux::Controls::Panel>()) {
        OneLine(panel);
    }
    // One icon every 32 pixels, as Windows has them further on. "ENG" takes
    // the room it needs instead of a second line.
    if (auto language = OfType(tray, L"SystemTray.LanguageTextIconContent", 14)) {
        Set(language, FrameworkElement::WidthProperty(), winrt::box_value(std::numeric_limits<double>::quiet_NaN()));
        Set(language, FrameworkElement::MinWidthProperty(), winrt::box_value(32.));
        if (auto letters = Child(language, L"InnerTextBlock", 4)) {
            Set(letters, wux::Controls::TextBlock::TextWrappingProperty(), winrt::box_value(wux::TextWrapping::NoWrap));
            Set(letters, wux::Controls::TextBlock::FontSizeProperty(), winrt::box_value(13.));
            Set(letters, wux::Controls::TextBlock::FontWeightProperty(), winrt::box_value(winrt::Windows::UI::Text::FontWeight{600}));
        }
    }
    if (icons && VisualTreeHelper::GetChildrenCount(icons)) {
        Set(icons, wux::Controls::StackPanel::PaddingProperty(), winrt::box_value(wux::Thickness{}));
        Set(icons, wux::Controls::StackPanel::SpacingProperty(), winrt::box_value(0.));
        // Only the icons themselves can be clicked in there. So there are no
        // gaps between them, and the last one goes on under our sign.
        bool room = g_switches;
        for (int i = VisualTreeHelper::GetChildrenCount(icons) - 1; i >= 0; i--) {
            auto place = VisualTreeHelper::GetChild(icons, i).as<FrameworkElement>();
            auto icon = OfType(place, L"SystemTray.IconView", 2);
            auto content = icon ? Child(icon, L"ContentGrid", 3) : nullptr;
            if (!content || place.Visibility() != wux::Visibility::Visible || icon.Visibility() != wux::Visibility::Visible) {
                continue;
            }
            double more = room ? 32 : 0;
            Set(icon, FrameworkElement::MinWidthProperty(), winrt::box_value(32 + more));
            Set(content, FrameworkElement::MarginProperty(), winrt::box_value(wux::Thickness{0, 0, more, 0}));
            // Another one was the last before, or Windows made it anew: at
            // sign-in the icons come one by one.
            if (icon.MinWidth() != 32 + more) {
                icon.MinWidth(32 + more);
            }
            if (content.Margin().Right != more) {
                content.Margin({0, 0, more, 0});
            }
            room = false;
        }
        if (g_switches) {
            Switches(button, icons);
        }
    }
}

void LookAll() {
    std::erase_if(g_icons, [](Icon const& icon) { return !icon.element.get(); });
    std::erase_if(g_frames, [](Frame const& frame) { return !frame.element.get(); });
    std::erase_if(g_changes, [](Change const& change) { return !change.element.get(); });
    std::erase_if(g_clocks, [](Clock const& clock) { return !clock.panel.get(); });
    std::erase_if(g_signs, [](Sign const& sign) { return !sign.panel.get(); });
    Forget();
    g_frameCount = (int)g_frames.size();
    for (auto& frame : g_frames) {
        try {
            if (auto element = frame.element.get()) {
                Center(frame);
                if (g_tidy || g_battery || g_drawn) {
                    Tidy(frame);
                }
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
    frame.layout = element.LayoutUpdated([which = winrt::make_weak(element)](auto const&, auto const&) {
        if (g_center) {
            CenterOf(which);
        }
        Soon();
    });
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
    Untidy();
}

void Leave() {
    if (g_timer) {
        g_timer.Stop();
        g_timer.Tick(g_tick);
        g_timer = nullptr;
    }
    for (auto& frame : g_frames) {
        if (auto element = frame.element.get()) {
            element.LayoutUpdated(frame.layout);
            element.ActualThemeChanged(frame.theme);
            element.PointerEntered(frame.pointer);
        }
        try {
            Decenter(frame);
        } catch (...) {
        }
    }
    g_frames.clear();
    RestoreAll();
    // Here, on the taskbar's thread, nobody is in the middle of it.
    UnhookMenu();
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
    static int turns, tries;
    switch (message) {
        // Another screen, or taskbars on all of them.
        case WM_DISPLAYCHANGE:
        case WM_SETTINGCHANGE:
            turns = 3;
            SetTimer(window, 1, 2000, nullptr);
            return 0;
        case WM_TIMER:
            if (wParam == 2) {
                // After an update of Windows the symbols take a moment: for ten minutes.
                if (HookMenu() || ++tries >= 120) {
                    KillTimer(window, 2);
                }
                return 0;
            }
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
        if (!HookMenu()) {
            SetTimer(g_window, 2, 5000, nullptr);
        }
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
    // Without a taskbar there was nobody to do it.
    UnhookMenu();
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
