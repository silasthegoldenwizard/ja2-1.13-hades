#pragma once
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <limits>
#include "native_surface.h"
#include "english.h"
extern INT16 gsRenderCenterX, gsRenderCenterY, gsScrollXIncrement;
extern INT16 gsVIEWPORT_WINDOW_START_Y, gsVIEWPORT_WINDOW_END_Y;
extern BOOLEAN gfRenderScroll, gfScrollPending, gfScrollInertia, gfNextRefreshFullScreen;
extern INT32 guiScrollDirection;

extern "C" bool __real__Z24BeginNativeOverlayScrollv();
extern "C" void __real__Z21RenderStaticWorldRectssssh(INT16, INT16, INT16, INT16, BOOLEAN);
extern "C" bool __real__Z25FinishNativeOverlayScrollii(INT32, INT32);
extern "C" void __real__Z22EndNativeOverlayScrollb(bool) noexcept;

namespace scroll_test {
namespace detail {
constexpr int W = 1280, H = 720;
constexpr std::size_t row_bytes = W * 2u;
enum class Phase { off, armed, busy, rect, finish, present, end, committed, done };
inline Phase phase = Phase::off;
inline int width, top, bottom;
inline BYTE strip[row_bytes * H];
inline std::uint64_t hash;

inline void require(bool ok, const char* why) noexcept {
    if (!ok) {
        std::fprintf(stderr, "scroll_test: %s\n", why);
        std::abort();
    }
}
inline bool outside_transaction() noexcept {
    return phase == Phase::off || phase == Phase::armed || phase == Phase::committed || phase == Phase::done;
}
inline std::size_t strip_bytes() noexcept { return 2u * width; }

struct Locked {
    UINT32 id;
    sgp::NativeSurfaceView view{};
    explicit Locked(UINT32 surface) : id(surface) {
        UINT32 pitch = 0;
        BYTE* p = LockVideoSurface(id, &pitch);
        require(p && sgp::LockedNativeSurfaceView(p, &view), "surface lock/view failed");
        require(view.data == p && view.width == W && view.height == H &&
                view.pitch == pitch && pitch >= row_bytes, "invalid RGB565 surface layout");
        const auto base = reinterpret_cast<std::uintptr_t>(p);
        require(view.bytes <= std::numeric_limits<std::uintptr_t>::max() - base &&
                view.bytes >= row_bytes &&
                (view.bytes - row_bytes) / pitch >= H - 1u, "invalid surface extent");
    }
    Locked(const Locked&) = delete;
    Locked& operator=(const Locked&) = delete;
    ~Locked() { UnLockVideoSurface(id); }
    const BYTE* row(int y) const noexcept {
        return view.data + std::size_t(y) * view.pitch + 2u * (W - width);
    }
};

inline void report() {
    const int x = gsRenderCenterX, y = gsRenderCenterY;
    event("sector_scroll_strip", 0, width, bottom - top);
    event("sector_scroll_hash", 0, static_cast<std::int32_t>(hash >> 32),
          static_cast<std::int32_t>(hash));
    event("sector_scroll", 0, x, y);
}
} // namespace detail

inline void arm() noexcept {
    using namespace detail;
    require(phase == Phase::off, "arm called twice");
    event("sector_scroll_from", 0, gsRenderCenterX, gsRenderCenterY);
    phase = Phase::armed;
}
inline void presented() noexcept {
    using namespace detail;
    if (phase == Phase::committed && !_KeyDown(RIGHTARROW) && !gfRenderScroll &&
        !gfScrollPending && !gfScrollInertia) {
        phase = Phase::done;
        event("sector_scroll_idle", 0, 0, 1);
    }
    if (outside_transaction()) return;
    require(phase == Phase::present, "unexpected successful Present565");
    phase = Phase::end;
}
// True if no test was requested, or the one requested transaction completed.
inline bool complete() noexcept {
    return detail::phase == detail::Phase::off || detail::phase == detail::Phase::done;
}

inline bool writeStrip(const char* descriptor) noexcept {
    if (!complete() || detail::phase != detail::Phase::done) return false;
    char* end = nullptr;
    const auto fd = std::strtol(descriptor, &end, 10);
    if (*end || fd < 3 || fd > std::numeric_limits<int>::max()) return false;
    auto* out = ::fdopen(static_cast<int>(fd), "wb");
    if (!out) return false;
    const auto size = detail::strip_bytes() * std::size_t(detail::bottom - detail::top);
    const auto written = std::fwrite(detail::strip, 1, size, out);
    return std::fclose(out) == 0 && written == size;
}
} // namespace scroll_test

extern "C" bool __wrap__Z24BeginNativeOverlayScrollv() {
    using namespace scroll_test::detail;
    require(outside_transaction(), "unexpected Begin");
    if (phase != Phase::armed || guiScrollDirection != 4 || gfRenderScroll != 1 ||
        gsScrollXIncrement <= 0)
        return __real__Z24BeginNativeOverlayScrollv();
    require(_KeyDown(RIGHTARROW) && !gfNextRefreshFullScreen, "missing Right or forced full frame");
    width = gsScrollXIncrement;
    top = gsVIEWPORT_WINDOW_START_Y;
    bottom = gsVIEWPORT_WINDOW_END_Y;
    require(width < W && top >= 0 && top < bottom && bottom <= H, "invalid strip bounds");
    phase = Phase::busy;
    require(__real__Z24BeginNativeOverlayScrollv(), "Begin failed");
    phase = Phase::rect;
    return true;
}

extern "C" void __wrap__Z21RenderStaticWorldRectssssh(
    INT16 l, INT16 t, INT16 r, INT16 b, BOOLEAN force) {
    using namespace scroll_test::detail;
    if (outside_transaction()) return __real__Z21RenderStaticWorldRectssssh(l, t, r, b, force);
    require(phase == Phase::rect, "unexpected RenderStaticWorldRect");
    require(l == W - width && t == top && r == W && b == bottom && force == 1,
            "unexpected exposed strip");
    phase = Phase::busy;
    const auto n = strip_bytes();
    {
        Locked back(BACKBUFFER);
        for (int y = top; y < bottom; ++y)
            std::memcpy(strip + std::size_t(y - top) * n, back.row(y), n);
    }
    __real__Z21RenderStaticWorldRectssssh(l, t, r, b, force);
    bool changed = false, nonzero = false;
    hash = UINT64_C(14695981039346656037);
    {
        Locked frame(FRAME_BUFFER);
        for (int y = top; y < bottom; ++y) {
            const BYTE* src = frame.row(y);
            BYTE* dst = strip + std::size_t(y - top) * n;
            changed = changed || std::memcmp(dst, src, n) != 0;
            for (std::size_t i = 0; i < n; ++i) {
                nonzero = nonzero || src[i] != 0;
                hash = (hash ^ src[i]) * UINT64_C(1099511628211);
            }
            std::memcpy(dst, src, n);
        }
    }
    require(nonzero && changed, "rendered strip is zero or unchanged");
    phase = Phase::finish;
}

extern "C" bool __wrap__Z25FinishNativeOverlayScrollii(INT32 dx, INT32 dy) {
    using namespace scroll_test::detail;
    if (outside_transaction()) return __real__Z25FinishNativeOverlayScrollii(dx, dy);
    require(phase == Phase::finish && dx == -width && dy == 0, "unexpected Finish or delta");
    phase = Phase::busy;
    {
        Locked back(BACKBUFFER);
        const auto n = strip_bytes();
        for (int y = top; y < bottom; ++y)
            require(std::memcmp(back.row(y), strip + std::size_t(y - top) * n, n) == 0,
                    "BACKBUFFER strip differs from rendered strip");
    }
    require(__real__Z25FinishNativeOverlayScrollii(dx, dy), "Finish failed");
    phase = Phase::present;
    return true;
}

extern "C" void __wrap__Z22EndNativeOverlayScrollb(bool success) noexcept {
    using namespace scroll_test::detail;
    if (outside_transaction()) return __real__Z22EndNativeOverlayScrollb(success);
    require(phase == Phase::end && success, "expected End(true) after successful Present565");
    phase = Phase::busy;
    __real__Z22EndNativeOverlayScrollb(success);
    phase = Phase::committed;
    report();
}
