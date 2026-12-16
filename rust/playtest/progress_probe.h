#pragma once
#include "types.h"
#include "Animated ProgressBar.h"
#include "native_surface.h"
#include "clip_state.h"
#include <array>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>
#include <algorithm>

extern SGPRect ClippingRect;

extern "C" {
void __real__Z30CreateLoadingScreenProgressBarh(UINT8);
void __real__Z30RemoveLoadingScreenProgressBarv();
void __real__Z17RenderProgressBarhj(UINT8, UINT32);
BOOLEAN __real__Z25ColorFillVideoSurfaceAreajiiiit(UINT32, INT32, INT32, INT32, INT32, UINT16);
BOOLEAN __real__Z9MusicPollh(BOOLEAN);
}

namespace progress_probe {
[[noreturn]] inline void fehlend() {
    std::fputs("Fortschrittsnachweis fehlt.\n", stderr);
    std::abort();
}

struct Row {
    unsigned kind, left, top, right, bottom;
    std::uint64_t startbits, endbits, lastbits;
    unsigned percentage, fill_right, color, byte_count, success, poll_count, reset;
};

inline std::uint64_t bits(const double& value) {
    static_assert(sizeof(double) == sizeof(std::uint64_t));
    std::uint64_t result;
    std::memcpy(&result, &value, sizeof result);
    return result;
}

inline Row snapshot(unsigned kind, const PROGRESSBAR* bar) {
    Row row{};
    row.kind = kind;
    if (bar) {
        row.left = bar->usBarLeft;
        row.top = bar->usBarTop;
        row.right = bar->usBarRight;
        row.bottom = bar->usBarBottom;
        row.startbits = bits(bar->rStart);
        row.endbits = bits(bar->rEnd);
        row.lastbits = bits(bar->rLastActual);
    }
    return row;
}

inline std::vector<Row>& rows() {
    static std::vector<Row> log;
    return log;
}

inline void record(const Row& row) noexcept {
    try {
        rows().push_back(row);
    } catch (...) {
        fehlend();
    }
}

struct Capture { Row row; bool seen = false; };
inline thread_local Capture* active = nullptr;

struct RenderScope {
    Capture* previous = active;
    explicit RenderScope(Capture& capture) { active = &capture; }
    ~RenderScope() { active = previous; }
};

struct SurfaceLock {
    UINT32 pitch = 0;
    BYTE* data = LockVideoSurface(FRAME_BUFFER, &pitch);
    ~SurfaceLock() { if (data) UnLockVideoSurface(FRAME_BUFFER); }
};

inline bool verify_pixels(INT32 l, INT32 t, INT32 r, INT32 b,
                          UINT16 color, unsigned& bytes) {
    static_assert(sizeof(UINT16) == 2);
    if (l >= r || t >= b) return true;
    const SurfaceLock lock;
    if (!lock.data || lock.pitch != 1280u * 2u + 8u) return false;
    for (INT32 y = t; y < b; ++y) {
        const BYTE* pixel = lock.data + static_cast<UINT32>(y) * lock.pitch + 2 * l;
        for (INT32 x = l; x < r; ++x, pixel += 2) {
            UINT16 actual;
            std::memcpy(&actual, pixel, 2);
            if (actual != color) return false;
            bytes += 2;
        }
    }
    return true;
}

inline bool finish() {
    std::FILE* file = std::fopen("progress.dat", "wx");
    if (!file) return false;
    bool ok = true;
    for (const Row& row : rows()) {
        if (std::fprintf(file, "%u %u %u %u %u %llu %llu %llu %u %u %u %u %u %u %u\n",
                         row.kind, row.left, row.top, row.right, row.bottom,
                         static_cast<unsigned long long>(row.startbits),
                         static_cast<unsigned long long>(row.endbits),
                         static_cast<unsigned long long>(row.lastbits),
                         row.percentage, row.fill_right, row.color, row.byte_count,
                         row.success, row.poll_count, row.reset) < 0) {
            ok = false;
            break;
        }
    }
    if (std::ferror(file)) ok = false;
    if (std::fclose(file) != 0) ok = false;
    return ok;
}
} // namespace progress_probe

extern "C" void __wrap__Z30CreateLoadingScreenProgressBarh(UINT8 reset) {
    using namespace progress_probe;
    __real__Z30CreateLoadingScreenProgressBarh(reset);
    if (!pBar[0]) fehlend();
    Row row = snapshot(1, pBar[0]);
    row.reset = reset;
    record(row);
}

extern "C" void __wrap__Z30RemoveLoadingScreenProgressBarv() {
    using namespace progress_probe;
    record(snapshot(3, pBar[0]));
    __real__Z30RemoveLoadingScreenProgressBarv();
    if (pBar[0]) fehlend();
}

extern "C" void __wrap__Z17RenderProgressBarhj(UINT8 id, UINT32 pct) {
    using namespace progress_probe;
    PROGRESSBAR* const bar = id < MAX_PROGRESSBARS ? pBar[id] : nullptr;
    if (id >= MAX_PROGRESSBARS) fehlend();
    if (!bar) {
        __real__Z17RenderProgressBarhj(id, pct);
        return;
    }
    const bool expected = id == 0 && !bar->fDrawBorder && bar->uiFrameBuffer == FRAME_BUFFER;
    Capture capture{snapshot(2, bar)};
    capture.row.percentage = pct;
    {
        const RenderScope scope(capture);
        __real__Z17RenderProgressBarhj(id, pct);
    }
    if (!expected || !capture.seen || pBar[id] != bar) fehlend();
    capture.row.lastbits = bits(pBar[id]->rLastActual);
    record(capture.row);
}

extern "C" BOOLEAN __wrap__Z25ColorFillVideoSurfaceAreajiiiit(
    UINT32 dst, INT32 l, INT32 t, INT32 r, INT32 b, UINT16 color) {
    using namespace progress_probe;
    Capture* const capture = active;
    if (!capture || capture->seen || capture->row.poll_count)
        return __real__Z25ColorFillVideoSurfaceAreajiiiit(dst, l, t, r, b, color);

    // Nur die erste Füllung gehört zum Balken.
    capture->seen = true;
    const SGPRect clip = ClippingRect;
    const BOOLEAN result = __real__Z25ColorFillVideoSurfaceAreajiiiit(dst, l, t, r, b, color);
    Row& row = capture->row;
    if (dst != FRAME_BUFFER || l != static_cast<INT32>(row.left) ||
        t != static_cast<INT32>(row.top) || b != static_cast<INT32>(row.bottom) ||
        r < l || r > static_cast<INT32>(row.right)) fehlend();

    const bool nonempty = l < r && t < b;
    if (result != (nonempty ? TRUE : FALSE)) fehlend();
    if (nonempty &&
        !verify_pixels(std::max<INT32>({l, 0, clip.iLeft}),
                       std::max<INT32>({t, 0, clip.iTop}),
                       std::min<INT32>({r, 1280, clip.iRight}),
                       std::min<INT32>({b, 720, clip.iBottom}),
                       color, row.byte_count)) fehlend();
    row.fill_right = static_cast<unsigned>(r);
    row.color = color;
    row.success = result == TRUE ? 1u : 0u;
    return result;
}

extern "C" BOOLEAN __wrap__Z9MusicPollh(BOOLEAN force) {
    using namespace progress_probe;
    Capture* const capture = active;
    const bool valid = !capture || (force == TRUE && ++capture->row.poll_count == 1 && capture->seen);
    const BOOLEAN result = __real__Z9MusicPollh(force);
    if (!valid) fehlend();
    return result;
}


namespace progress_probe {
namespace hint_observer {
constexpr std::size_t row_bytes = 2560;
constexpr std::size_t rows = 32;
constexpr std::size_t band_bytes = rows * row_bytes;
constexpr std::size_t packet_bytes = 22;

struct Bands {
    std::array<std::uint8_t, band_bytes> before, after;
};

inline const LOADSCREENHINT_STRUCT* match(STR16 text)
{
    static const bool enabled = std::getenv("JA2_TEST_HINT") != nullptr;
    if (!enabled || text == nullptr || !loading_probe::main_thread()) return nullptr;

    for (unsigned i = 1; i <= 16; ++i) {
        const auto& slot = zLoadScreenHint[i];
        if (text == slot.szName) return &slot;
    }
    return nullptr;
}

inline bool copy_band(std::array<std::uint8_t, band_bytes>& dst)
{
    SurfaceLock lock;
    if (lock.data == nullptr || lock.pitch != 2568) return false;
    for (std::size_t row = 0; row < rows; ++row)
        std::memcpy(dst.data() + row * row_bytes,
                    lock.data + (570 + row) * lock.pitch, row_bytes);
    return true;
}

[[noreturn]] inline void fail() noexcept
{
    progress_probe::fehlend();
}
} // namespace hint_observer
} // namespace progress_probe

extern "C" UINT16 __real__Z20DisplayWrappedStringttthihPwhhj(
    UINT16 x, UINT16 y, UINT16 width, UINT8 gap, INT32 font, UINT8 fg,
    STR16 text, UINT8 bg, BOOLEAN dirty, UINT32 align);

extern "C" UINT16 __wrap__Z20DisplayWrappedStringttthihPwhhj(
    UINT16 x, UINT16 y, UINT16 width, UINT8 gap, INT32 font, UINT8 fg,
    STR16 text, UINT8 bg, BOOLEAN dirty, UINT32 align)
{
    namespace obs = progress_probe::hint_observer;
    obs::Bands* bands = nullptr;
    bool matched = false, bad = false;
    try {
        if (const auto* slot = obs::match(text)) {
            constexpr wchar_t expected[] = L"Astra hint 42";
            matched = true;
            bad = std::memcmp(slot->szName, expected, sizeof expected) != 0 ||
                  !slot->fAlreadyShown || slot->usFlags != LOADSCREEN_LORE ||
                  x != 0 || y != 570 || width != 1280 || gap != 2 || dirty != TRUE;
            static bool first = true;
            if (!bad && first) {
                first = false;
                static obs::Bands storage;
                bands = &storage;
                bad = !obs::copy_band(bands->before);
            }
        }
    } catch (...) { bad = true; }

    // Auch bei Prüffehlern genau einmal und ohne gehaltenen Lock zeichnen.
    const UINT16 result = __real__Z20DisplayWrappedStringttthihPwhhj(
        x, y, width, gap, font, fg, text, bg, dirty, align);
    if (bad) obs::fail();
    if (!matched) return result;

    try {
        if (bands && (!obs::copy_band(bands->after) ||
                      std::memcmp(bands->before.data(), bands->after.data(),
                                  obs::band_bytes) == 0)) obs::fail();
        if (result == 0) obs::fail();
        const auto size = obs::packet_bytes + (bands ? 2 * obs::band_bytes : 0);
        std::uint8_t* p = loading_probe::insert_packet(loading_probe::trace().size(), size);
        *p++ = 3;
        loading_probe::put16(p, x);
        loading_probe::put16(p, y);
        loading_probe::put16(p, width);
        *p++ = gap;
        loading_probe::put32(p, static_cast<std::uint32_t>(font));
        *p++ = fg;
        *p++ = bg;
        *p++ = dirty;
        loading_probe::put32(p, align);
        loading_probe::put16(p, result);
        *p++ = bands ? 1 : 0;
        if (bands) {
            std::memcpy(p, bands->before.data(), obs::band_bytes);
            std::memcpy(p + obs::band_bytes, bands->after.data(), obs::band_bytes);
        }
    } catch (...) { obs::fail(); }
    return result;
}
