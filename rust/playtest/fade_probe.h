#pragma once

#include "types.h"
#include "native_surface.h"
#include "screenids.h"
#include "Fade Screen.h"
#include <cstddef>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>

extern UINT16 SCREEN_WIDTH, SCREEN_HEIGHT;
extern UINT32 guiSAVEBUFFER, guiRENDERBUFFER, guiExitScreen;
extern INT16 gsFadeCount, gsFadeRealCount, gsFadeLimit;
extern BOOLEAN gfFadeInitialized, gfFadeInVideo;
extern INT8 gbFadeType;
extern "C" UINT32 __real__Z16FadeScreenHandlev();

namespace fade_probe {
constexpr UINT16 width = 1280, height = 720;
constexpr std::size_t row_bytes = std::size_t{width} * 2;
static_assert(FADE_SCREEN == 13);

inline void check(bool ok, const char* why) {
    if (ok) return;
    std::fprintf(stderr, "fade_probe: %s\n", why);
    std::abort();
}

struct Image {
    std::size_t pitch = 0;
    std::vector<BYTE> bytes;
    const BYTE* row(std::size_t y) const { return bytes.data() + y * pitch; }
};

inline Image snapshot(UINT32 id) {
    UINT16 w = 0, h = 0;
    UINT8 bpp = 0;
    check(GetVideoSurfaceDescription(id, &w, &h, &bpp) != 0, "surface description");
    check(w == width && h == height && bpp == 16, "surface format");
    UINT32 pitch = 0;
    const BYTE* src = LockVideoSurface(id, &pitch);
    check(src != nullptr, "surface lock");
    struct Unlock {
        UINT32 id;
        ~Unlock() { UnLockVideoSurface(id); }
    } unlock{id};
    check(pitch >= row_bytes, "surface pitch");
    Image image{pitch, std::vector<BYTE>(std::size_t{pitch} * height)};
    std::memcpy(image.bytes.data(), src, image.bytes.size());
    return image;
}

struct Fade {
    int kind = 0;
    UINT32 exit = 0;
    int steps = 0;
    unsigned long long waits = 0;
    std::size_t visible = 0, padding = 0;
};
inline bool active = false;
inline Fade current;
inline std::vector<Fade> completed;

inline void verify_image(const Image& before, Fade& fade) {
    check(SCREEN_WIDTH == width && SCREEN_HEIGHT == height, "screen size");
    const Image frame = snapshot(FRAME_BUFFER);
    check(frame.pitch == before.pitch, "frame pitch changed");
    Image save;
    if (fade.kind == FADE_IN_REALFADE) {
        const UINT32 save_id = guiSAVEBUFFER;
        HVSURFACE a = nullptr, b = nullptr;
        check(guiRENDERBUFFER == FRAME_BUFFER && save_id != FRAME_BUFFER &&
              GetVideoSurface(&a, FRAME_BUFFER) && GetVideoSurface(&b, save_id) &&
              a != nullptr && b != nullptr && a != b, "buffer IDs");
        save = snapshot(save_id);
    }
    const BYTE black[row_bytes]{};
    const std::size_t pad = frame.pitch - row_bytes;
    for (std::size_t y = 0; y < height; ++y) {
        const BYTE* expected = fade.kind == FADE_IN_REALFADE ? save.row(y) : black;
        check(std::memcmp(frame.row(y), expected, row_bytes) == 0, "visible pixels");
        if (pad != 0)
            check(std::memcmp(frame.row(y) + row_bytes, before.row(y) + row_bytes,
                              pad) == 0, "frame padding");
    }
    fade.visible = row_bytes * height;
    fade.padding = pad * height;
}

inline bool finish() {
    check(!active, "incomplete fade");
    std::FILE* file = std::fopen("fade.dat", "wx");
    check(file != nullptr, "cannot create fade.dat");
    bool ok = true;
    for (const Fade& fade : completed) {
        if (std::fprintf(file, "%d %u %d %llu %zu %zu\n", fade.kind,
                         static_cast<unsigned>(fade.exit), fade.steps, fade.waits,
                         fade.visible, fade.padding) < 0)
            ok = false;
    }
    const int closed = std::fclose(file);
    check(ok && closed == 0, "cannot write fade.dat");
    return true;
}

inline UINT32 run() {
    const int kind = gbFadeType;
    check(kind == FADE_IN_REALFADE || kind == FADE_OUT_REALFADE, "unexpected fade type");
    const int limit = kind == FADE_IN_REALFADE ? 8 : 10;
    check(gfFadeInitialized && !gfFadeInVideo && gsFadeLimit == limit, "entry state");
    if (!active) {
        current = Fade{kind, guiExitScreen};
        active = true;
    }
    check(kind == current.kind && guiExitScreen == current.exit, "fade identity");
    const int count = gsFadeCount;
    check(count == current.steps && count <= limit && gsFadeRealCount == count - 1,
          "entry counters");

    Image before;
    if (count == limit) before = snapshot(FRAME_BUFFER);
    const UINT32 result = __real__Z16FadeScreenHandlev();

    check(gbFadeType == kind && !gfFadeInVideo && gsFadeLimit == limit &&
          guiExitScreen == current.exit, "return state");
    if (gsFadeCount == count) {
        check(gsFadeRealCount == count - 1 && gfFadeInitialized &&
              result == FADE_SCREEN, "wait state");
        ++current.waits;
    } else {
        check(gsFadeCount == count + 1 && gsFadeRealCount == count, "progress counters");
        ++current.steps;
        if (count == limit) {
            check(!gfFadeInitialized && result == current.exit, "completion state");
            verify_image(before, current);
            completed.push_back(current);
            active = false;
        } else {
            check(gfFadeInitialized && result == FADE_SCREEN, "progress state");
        }
    }
    return result;
}
}

extern "C" UINT32 __wrap__Z16FadeScreenHandlev() {
    return fade_probe::run();
}
