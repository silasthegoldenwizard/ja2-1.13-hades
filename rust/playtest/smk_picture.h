#pragma once
#include "himage.h"
#include <array>
#include <cstring>
#include <vector>

namespace smk_picture {
namespace detail {
using smk_lifetime::active;
using smk_lifetime::Phase;
using smk_lifetime::Scope;
using smk_lifetime::detail::Step;
namespace life = smk_lifetime::detail;

constexpr UINT32 target_w = 1280, target_h = 720, target_pitch = 2568;
constexpr UINT32 left = 320, top = 120;
constexpr std::size_t target_bytes = 1848960;
static_assert(target_bytes == target_pitch * target_h && sizeof(UINT16) == 2);

struct Geometry { UINT32 w = 0, h = 0; };
struct Capture {
    Geometry source;
    UINT32 pitch = 0;
    std::uint32_t locks = 0, unlocks = 0;
    std::vector<BYTE> bytes, expected;
    std::uint32_t sampled = 0;
    bool different = false;
};

inline Capture captures[3];
inline bool finished = false;

using loading_probe::require;

inline Scope& poll(Step step) {
    require(active && active->phase == Phase::Poll && active->step == step &&
          active->video && active->video->decoder && active->video->gets);
    return *active;
}

inline unsigned slot(const Scope& s) {
    const auto i = s.video - life::videos;
    require(i >= 0 && i < 3 && static_cast<unsigned>(i) < life::used);
    return static_cast<unsigned>(i);
}
} // namespace detail

inline void finish() {
    using namespace detail;
    require(loading_probe::main_thread() && !active && !finished &&
          life::used <= 3);
    finished = true;
    for (unsigned i = 0; i < life::used; ++i) {
        const auto& v = life::videos[i];
        const auto& c = captures[i];
        require(!v.decoder && v.closes == 1 && v.gets &&
              c.locks == v.gets && c.unlocks == v.gets && c.expected.empty() &&
              (!v.ended || c.different) &&
              c.bytes.size() == target_bytes && c.pitch == target_pitch);
        auto* p = loading_probe::insert_packet(loading_probe::trace().size(),
                                               10 + target_bytes);
        *p++ = 7;
        *p++ = static_cast<std::uint8_t>(i);
        loading_probe::put16(p, static_cast<std::uint16_t>(c.source.w));
        loading_probe::put16(p, static_cast<std::uint16_t>(c.source.h));
        loading_probe::put32(p, c.pitch);
        std::memcpy(p, c.bytes.data(), target_bytes);
    }
}
} // namespace smk_picture

extern "C" {
const unsigned char* __real_smk_get_palette(smk_t*);
char __real_smk_info_video(smk_t*, unsigned long*, unsigned long*, unsigned char*);
BYTE* __real__Z16LockVideoSurfacejPj(UINT32, UINT32*);
void __real__Z18UnLockVideoSurfacej(UINT32);

const unsigned char* __wrap_smk_get_palette(smk_t* d) {
    using namespace smk_picture::detail;
    if (!active) return __real_smk_get_palette(d);
    auto& s = poll(Step::Pixels);
    require(d == s.video->decoder && s.pixels && !s.palette);
    s.step = Step::Busy;
    s.palette = __real_smk_get_palette(d);
    require(s.palette != nullptr);
    s.step = Step::Colors;
    return s.palette;
}

char __wrap_smk_info_video(smk_t* d, unsigned long* w, unsigned long* h,
                           unsigned char* yscale) {
    using namespace smk_picture::detail;
    if (!active) return __real_smk_info_video(d, w, h, yscale);
    auto& s = poll(Step::Colors);
    require(d == s.video->decoder && s.pixels && s.palette &&
          w && h && w != h && !yscale && !s.width && !s.height);
    s.step = Step::Busy;
    const char result = __real_smk_info_video(d, w, h, yscale);
    require(static_cast<signed char>(result) >= 0 &&
          *w && *w <= target_w - left && *h && *h <= target_h - top);
    s.width = static_cast<UINT32>(*w);
    s.height = static_cast<UINT32>(*h);
    s.step = Step::Geometry;
    return result;
}

BYTE* __wrap__Z16LockVideoSurfacejPj(UINT32 id, UINT32* pitch) {
    using namespace smk_picture::detail;
    if (bink_picture::active) {
        require(!active && pitch);
        auto* buffer = __real__Z16LockVideoSurfacejPj(id, pitch);
        require(buffer);
        bink_picture::locked(id, buffer, *pitch);
        return buffer;
    }
    if (!active) return __real__Z16LockVideoSurfacejPj(id, pitch);
    auto& s = poll(Step::Geometry);
    require(id == FRAME_BUFFER && pitch && s.pixels && s.palette &&
          !s.buffer && !s.pitch && s.width && s.height);
    const auto i = slot(s);
    auto& c = captures[i];
    const bool first = s.video->gets == 1;
    require(c.locks == c.unlocks && c.locks == s.video->gets - 1);
    if (first) require(s.video->next == 0 && i + 1 == life::used && c.bytes.empty());

    s.step = Step::Busy;
    auto* buffer = __real__Z16LockVideoSurfacejPj(id, pitch);
    sgp::NativeSurfaceView view{};
    require(buffer && sgp::LockedNativeSurfaceView(buffer, &view));
    require(view.data == buffer && view.width == target_w && view.height == target_h &&
          view.pitch == target_pitch && *pitch == view.pitch && view.bytes == target_bytes);
    s.buffer = buffer;
    s.pitch = view.pitch;
    ++c.locks;

    if (first) {
        c.source = {s.width, s.height};
        c.pitch = view.pitch;
    }
    require(c.source.w == s.width && c.source.h == s.height);
    if (first || (!c.different && c.sampled != s.video->next)) {
        c.sampled = s.video->next;
        c.expected.assign(buffer, buffer + target_bytes);
        std::array<UINT16, 256> colors{};
        for (unsigned index = 0; index < colors.size(); ++index) {
            const auto* rgb = s.palette + 3u * index;
            colors[index] = Get16BPPColor(FROMRGB(rgb[0], rgb[1], rgb[2]));
        }
        for (UINT32 y = 0; y < s.height; ++y) {
            const auto offset = (top + y) * target_pitch + left * 2u;
            for (UINT32 x = 0; x < s.width; ++x) {
                const auto color = colors[s.pixels[y * s.width + x]];
                std::memcpy(c.expected.data() + offset + x * 2u, &color, sizeof color);
            }
            if (!first && std::memcmp(c.expected.data() + offset, c.bytes.data() + offset,
                                     s.width * 2u) != 0)
                c.different = true;
        }
    }
    s.step = Step::Locked;
    return buffer;
}

void __wrap__Z18UnLockVideoSurfacej(UINT32 id) {
    using namespace smk_picture::detail;
    if (bink_picture::active) bink_picture::unlock(id);
    if (!active) {
        __real__Z18UnLockVideoSurfacej(id);
        return;
    }
    auto& s = poll(Step::Locked);
    auto& c = captures[slot(s)];
    require(id == FRAME_BUFFER && s.buffer && s.pitch == target_pitch &&
          c.locks == s.video->gets && c.unlocks == c.locks - 1);

    s.step = Step::Busy;
    if (!c.expected.empty()) {
        require(c.expected.size() == target_bytes &&
                std::memcmp(c.expected.data(), s.buffer, target_bytes) == 0);
        if (s.video->gets == 1) c.bytes.assign(s.buffer, s.buffer + target_bytes);
        c.expected.clear();
    }
    s.pixels = s.palette = nullptr;
    s.buffer = nullptr;
    s.pitch = 0;
    __real__Z18UnLockVideoSurfacej(id);
    ++c.unlocks;
    s.step = Step::End;
}
}
