#include <X11/Xlib.h>
#include <X11/Xatom.h>
#include <X11/Xutil.h>
#include <X11/keysym.h>

#include <array>
#include <cstdio>
#include <cstdlib>
#include <cstring>

extern "C" int XTestFakeKeyEvent(Display*, unsigned int, Bool, unsigned long);
extern "C" int XTestFakeButtonEvent(Display*, unsigned int, Bool, unsigned long);

Window GameWindow(Display* d, unsigned long pid)
{
    Window root = DefaultRootWindow(d), top = 0, parent = 0, *children = nullptr;
    unsigned count = 0;
    if (!XQueryTree(d, root, &top, &parent, &children, &count)) return 0;
    Window result = 0;
    const Atom pidProperty = XInternAtom(d, "_NET_WM_PID", False);
    for (unsigned i = 0; i < count; ++i) {
        XWindowAttributes attr{};
        if (!XGetWindowAttributes(d, children[i], &attr) || attr.map_state != IsViewable
                || attr.width < 640 || attr.height < 480) continue;
        Atom actual = 0;
        int format = 0;
        unsigned long n = 0, left = 0;
        unsigned char* data = nullptr;
        const auto rc = XGetWindowProperty(d, children[i], pidProperty, 0, 1, False, XA_CARDINAL,
                                          &actual, &format, &n, &left, &data);
        const bool match = rc == Success && format == 32 && n == 1 && data
            && *reinterpret_cast<unsigned long*>(data) == pid;
        if (data) XFree(data);
        if (match) {
            result = children[i];
            break;
        }
    }
    XFree(children);
    return result;
}

bool MenuFrame(Display* d, Window window)
{
    constexpr int width = 1280, height = 720;
    XWindowAttributes attr{};
    if (!XGetWindowAttributes(d, window, &attr) || attr.width != width || attr.height != height ||
        attr.map_state != IsViewable || attr.depth != 24) return false;
    XImage* image = XGetImage(d, window, 0, 0, width, height, AllPlanes, ZPixmap);
    if (!image) return false;
    bool ok = image->red_mask == 0xff0000 && image->green_mask == 0xff00 && image->blue_mask == 0xff;
    std::array<unsigned char, 3 * width> row;
    for (int y = 0; ok && y < height; ++y) {
        for (int x = 0; x < width; ++x) {
            const auto pixel = XGetPixel(image, x, y);
            row[3 * x] = static_cast<unsigned char>(pixel >> 16);
            row[3 * x + 1] = static_cast<unsigned char>(pixel >> 8);
            row[3 * x + 2] = static_cast<unsigned char>(pixel);
        }
        ok = std::fwrite(row.data(), 1, row.size(), stdout) == row.size();
    }
    XDestroyImage(image);
    return ok && std::fflush(stdout) == 0;
}

bool Key(Display* d, const char* action)
{
    if (std::strcmp(action, "Ctrl+Tab") == 0) {
        const auto control = XKeysymToKeycode(d, XK_Control_L);
        const auto tab = XKeysymToKeycode(d, XK_Tab);
        if (!control || !tab || !XTestFakeKeyEvent(d, control, True, 0)) return false;
        const bool pressed = XTestFakeKeyEvent(d, tab, True, 45);
        const bool released = XTestFakeKeyEvent(d, tab, False, 90);
        return XTestFakeKeyEvent(d, control, False, 0) && pressed && released;
    }
    const bool alt = std::strncmp(action, "Alt+", 4) == 0;
    const auto key = XKeysymToKeycode(d, XStringToKeysym(alt ? action + 4 : action));
    const auto altKey = XKeysymToKeycode(d, XK_Alt_L);
    if (!key || (alt && !altKey)) return false;
    if (alt && !XTestFakeKeyEvent(d, altKey, True, 0)) return false;
    return XTestFakeKeyEvent(d, key, True, alt ? 45 : 0)
        && XTestFakeKeyEvent(d, key, False, 90);
}

int main(int argc, char** argv)
{
    if (argc != 3) return 1;
    Display* d = XOpenDisplay(nullptr);
    if (!d) return 1;
    const Window window = GameWindow(d, std::strtoul(argv[1], nullptr, 10));
    if (!window) {
        XCloseDisplay(d);
        return 2;
    }
    const char* action = argv[2];
    bool ok = true;
    if (std::strcmp(action, "focus") == 0) {
        XSetInputFocus(d, window, RevertToParent, CurrentTime);
        XWarpPointer(d, None, window, 0, 0, 0, 0, 4, 4);
    } else if (std::strcmp(action, "menu-frame") == 0) {
        ok = MenuFrame(d, window);
    } else if (std::strcmp(action, "CtrlDown") == 0 || std::strcmp(action, "CtrlUp") == 0 ||
               std::strcmp(action, "ShiftDown") == 0 || std::strcmp(action, "ShiftUp") == 0) {
        const auto key = XKeysymToKeycode(d, action[0] == 'C' ? XK_Control_L : XK_Shift_L);
        ok = key && XTestFakeKeyEvent(d, key, std::strstr(action, "Down") != nullptr, 0);
    } else if (std::strcmp(action, "RightDown") == 0 || std::strcmp(action, "RightUp") == 0) {
        const auto key = XKeysymToKeycode(d, XK_Right);
        ok = key && XTestFakeKeyEvent(d, key, std::strcmp(action, "RightDown") == 0, 0);
    } else if (std::strcmp(action, "AltUp") == 0) {
        ok = XTestFakeKeyEvent(d, XKeysymToKeycode(d, XK_Alt_L), False, 0);
    } else if (std::strcmp(action, "close") == 0) {
        XEvent ev{};
        ev.xclient.type = ClientMessage;
        ev.xclient.window = window;
        ev.xclient.format = 32;
        ev.xclient.message_type = XInternAtom(d, "WM_PROTOCOLS", False);
        ev.xclient.data.l[0] = XInternAtom(d, "WM_DELETE_WINDOW", False);
        ev.xclient.data.l[1] = CurrentTime;
        ok = XSendEvent(d, window, False, NoEventMask, &ev) != 0;
    } else {
        Window focus{};
        int revert = 0;
        XGetInputFocus(d, &focus, &revert);
        ok = focus == window;
        const bool move = std::strncmp(action, "move-", 5) == 0;
        const bool right = std::strncmp(action, "right-", 6) == 0;
        if (move || right || std::strncmp(action, "click-", 6) == 0) {
            int x, y;
            char extra;
            XWindowAttributes attr{};
            ok = ok && std::sscanf(action + (move ? 5 : 6), "%4d-%4d%c", &x, &y, &extra) == 2 &&
                 XGetWindowAttributes(d, window, &attr) && 0 <= x && x < attr.width &&
                 0 <= y && y < attr.height && XWarpPointer(d, None, window, 0, 0, 0, 0, x, y);
            const unsigned button = right ? Button3 : Button1;
            if (!move) ok = ok && XTestFakeButtonEvent(d, button, True, 90) && XTestFakeButtonEvent(d, button, False, 90);
        } else if (std::strcmp(action, "wheel-up") == 0 || std::strcmp(action, "wheel-down") == 0) {
            const unsigned button = std::strcmp(action, "wheel-up") == 0 ? Button4 : Button5;
            ok = ok && XTestFakeButtonEvent(d, button, True, 0) && XTestFakeButtonEvent(d, button, False, 0);
        } else {
            ok = ok && Key(d, action);
        }
    }
    XSync(d, False);
    XCloseDisplay(d);
    return ok ? 0 : 3;
}
