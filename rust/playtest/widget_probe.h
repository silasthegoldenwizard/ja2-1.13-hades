#pragma once
#include <cinttypes>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <limits>

extern INT32 iMenuButtons[], iMenuImages[];
extern UINT16 gusMainMenuButtonWidths[];
extern UINT32 MAINMENU_X, MAINMENU_Y, MAINMENU_Y_SPACE;
extern MOUSE_REGION gBackRegion;

namespace widget_probe {
using U32 = std::uint32_t;
constexpr unsigned slots = 6;

struct Row {
    INT32 button = -1, image = -1;
    int width = 0, x = 0, y = 0, right = 0, bottom = 0, enabled = 0;
};

inline struct State {
    Row rows[slots];
    U32 inits = 0, adds = 0, removes = 0, buttons = 0, images = 0;
    U32 frames = 0, restores = 0, positive = 0;
    U32 menuX = 0, menuY = 0, menuSpace = 0;
    unsigned step = 0, frameCalls = 0;
    bool frame = false, error = false;
} state;

// Nur die äußeren Aufrufe auf dem GUI-Thread zählen.
struct Guard {
    bool& active;
    const bool direct;
    explicit Guard(bool& flag) : active(flag), direct(!flag) { active = true; }
    ~Guard() { if (direct) active = false; }
};
inline thread_local bool inRegion = false, inRelease = false;

inline void increment(U32& n) {
    if (n == (std::numeric_limits<U32>::max)()) state.error = true;
    else ++n;
}

inline void captureInit() {
    increment(state.inits);
    const bool first = state.inits == 1;
    if (!first) state.error = true;
    else {
        state.menuX = MAINMENU_X;
        state.menuY = MAINMENU_Y;
        state.menuSpace = MAINMENU_Y_SPACE;
    }

    Row rows[slots];
    for (unsigned i = 0; i < slots; ++i) {
        Row& r = rows[i];
        r.button = iMenuButtons[i];
        r.image = iMenuImages[i];
        r.width = gusMainMenuButtonWidths[i];
        if (r.image < 0) state.error = true;
        for (unsigned j = 0; j < i; ++j)
            if (rows[j].button == r.button) state.error = true;

        if (r.button < 0 || static_cast<std::size_t>(r.button) >= ButtonList.size()) {
            state.error = true;
        } else if (const GUI_BUTTON* b = ButtonList[static_cast<std::size_t>(r.button)]) {
            r.x = b->XLoc;
            r.y = b->YLoc;
            r.right = b->Area.RegionBottomRightX;
            r.bottom = b->Area.RegionBottomRightY;
            r.enabled = (b->uiFlags & BUTTON_ENABLED) != 0;
            if (b->UserData[0] != static_cast<UINT32>(i) ||
                b->Area.RegionTopLeftX != r.x || b->Area.RegionTopLeftY != r.y)
                state.error = true;
        } else {
            state.error = true;
        }
        if (first) state.rows[i] = r;
    }
}

inline void release(bool image, INT32 id) {
    if (!state.inits || state.step == 2 * slots || id < 0) return;
    bool captured = false;
    for (const Row& r : state.rows)
        if (id == (image ? r.image : r.button)) captured = true;
    if (!captured) return;

    increment(image ? state.images : state.buttons);
    const Row& expected = state.rows[state.step / 2];
    if (image != (state.step % 2 != 0) ||
        id != (image ? expected.image : expected.button)) {
        state.error = true;
    } else {
        ++state.step;
    }
}

inline void beginFrame() {
    increment(state.frames);
    if (!state.inits || state.frame) state.error = true;
    if (state.frame) return;
    state.frame = true;
    state.frameCalls = 0;
}

inline void endFrame() {
    if (!state.frame || state.frameCalls != slots) state.error = true;
    state.frame = false;
}

inline bool checkRestore(INT16 left, INT16 top, INT16 width, INT16 height) {
    if (!state.frame || state.frameCalls == slots) return false;
    const Row& r = state.rows[state.frameCalls++];
    increment(state.restores);
    if (!state.inits || left != r.x ||
        top != r.y - 1 ||
        width != r.width + 1 ||
        height != 23)
        state.error = true;
    return true;
}

inline bool finish() {
    if (state.inits != 1 || state.adds != 1 || state.removes != 1 ||
        state.buttons != slots || state.images != slots || state.step != 2 * slots ||
        state.frame || !state.frames ||
        state.restores != std::uint64_t{state.frames} * slots ||
        state.positive > state.restores)
        state.error = true;

    std::FILE* file = std::fopen("widgets.dat", "wx");
    if (!file) {
        state.error = true;
        return false;
    }
    bool ok = std::fprintf(file,
        "%" PRIu32 " %" PRIu32 " %" PRIu32 " %" PRIu32 " %" PRIu32 " %" PRIu32
        " %" PRIu32 " %" PRIu32 " %" PRIu32 " %" PRIu32 " %" PRIu32 " %" PRIu32 "\n",
        state.inits, state.adds, state.removes, state.buttons, state.images, state.frames,
        state.restores, state.positive, state.menuX, state.menuY, state.menuSpace,
        static_cast<U32>(state.error)) >= 0;
    for (const Row& r : state.rows)
        if (std::fprintf(file, "%d %d %d %d %d %d\n",
                         r.width, r.x, r.y, r.right, r.bottom, r.enabled) < 0)
            ok = false;
    if (std::ferror(file)) ok = false;
    if (std::fclose(file) != 0) ok = false;
    if (!ok) state.error = true;
    return !state.error;
}
} // namespace widget_probe

extern "C" {
BOOLEAN __real__Z12InitMainMenuv();
INT32 __real__Z14MSYS_AddRegionP13_MOUSE_REGION(MOUSE_REGION*);
void __real__Z17MSYS_RemoveRegionP13_MOUSE_REGION(MOUSE_REGION*);
void __real__Z12RemoveButtoni(INT32);
void __real__Z17UnloadButtonImagei(INT32);
BOOLEAN __real__Z27RestoreExternBackgroundRectssss(INT16, INT16, INT16, INT16);

BOOLEAN __wrap__Z12InitMainMenuv() {
    const BOOLEAN result = __real__Z12InitMainMenuv();
    if (result != FALSE) widget_probe::captureInit();
    return result;
}
INT32 __wrap__Z14MSYS_AddRegionP13_MOUSE_REGION(MOUSE_REGION* region) {
    widget_probe::Guard guard(widget_probe::inRegion);
    const bool count = guard.direct && region == &gBackRegion;
    const INT32 result = __real__Z14MSYS_AddRegionP13_MOUSE_REGION(region);
    if (count) widget_probe::increment(widget_probe::state.adds);
    return result;
}
void __wrap__Z17MSYS_RemoveRegionP13_MOUSE_REGION(MOUSE_REGION* region) {
    widget_probe::Guard guard(widget_probe::inRegion);
    if (guard.direct && region == &gBackRegion)
        widget_probe::increment(widget_probe::state.removes);
    __real__Z17MSYS_RemoveRegionP13_MOUSE_REGION(region);
}
void __wrap__Z12RemoveButtoni(INT32 id) {
    widget_probe::Guard guard(widget_probe::inRelease);
    if (guard.direct) widget_probe::release(false, id);
    __real__Z12RemoveButtoni(id);
}
void __wrap__Z17UnloadButtonImagei(INT32 id) {
    widget_probe::Guard guard(widget_probe::inRelease);
    if (guard.direct) widget_probe::release(true, id);
    __real__Z17UnloadButtonImagei(id);
}
BOOLEAN __wrap__Z27RestoreExternBackgroundRectssss(INT16 l, INT16 t, INT16 w, INT16 h) {
    const bool count = widget_probe::checkRestore(l, t, w, h);
    const BOOLEAN result = __real__Z27RestoreExternBackgroundRectssss(l, t, w, h);
    if (count && result != FALSE) widget_probe::increment(widget_probe::state.positive);
    return result;
}
} // extern "C"
