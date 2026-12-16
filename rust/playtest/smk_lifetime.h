#pragma once
#include <cinttypes>
#include <cstdint>
#include <cstdio>
#include <limits>

#ifdef JA2_TEST_AUDIO_SOURCES
namespace position_probe { inline bool stop(UINT32 id); }
#endif
struct smk_t;
extern "C" {
smk_t* __real_smk_open_memory(const unsigned char*, unsigned long);
char __real_smk_info_all(smk_t*, unsigned long*, unsigned long*, double*);
const unsigned char* __real_smk_get_video(smk_t*);
void __real_smk_close(smk_t*);
BOOLEAN __real__Z9SoundStopj(UINT32);
}

namespace smk_lifetime {
using loading_probe::require;
enum class Phase { Open, Poll, Close };

namespace detail {
constexpr UINT32 silent = 0xffffffffu;
enum class Step { Start, Memory, Info, First, Audio, Next, Done, Stop, End, Busy, Pixels, Colors, Geometry, Locked };
struct Video {
    smk_t* decoder = nullptr;
    UINT32 id = silent;
    std::uint32_t polls = 0, gets = 0, next = 0, ended = 0;
    std::uint32_t stops = 0, closes = 0, opens = 0;
};
inline Video videos[3]{};
inline unsigned used = 0, empty_closes = 0;

inline void bump(std::uint32_t& n) {
    require(n < std::numeric_limits<std::uint32_t>::max());
    ++n;
}
inline Video* find(smk_t* d) {
    if (d) for (auto& v : videos) if (v.decoder == d) return &v;
    return nullptr;
}
} // namespace detail

struct Scope;
inline thread_local Scope* active = nullptr;
struct Scope {
    const bool enabled;
    const Phase phase;
    detail::Step step = detail::Step::Start;
    detail::Video* video = nullptr;
    UINT32 stopped = detail::silent;
    const unsigned char* pixels = nullptr;
    const unsigned char* palette = nullptr;
    BYTE* buffer = nullptr;
    UINT32 pitch = 0, width = 0, height = 0;

    Scope(bool on, Phase event) : enabled(on), phase(event) {
        if (!enabled) return;
        require(loading_probe::main_thread());
        require(!active);
        if (phase == Phase::Open) {
            require(detail::used < 3);
            video = &detail::videos[detail::used++];
        }
        active = this;
    }
    Scope(const Scope&) = delete;
    Scope& operator=(const Scope&) = delete;
    ~Scope() {
        using detail::Step;
        if (!enabled) return;
        require(active == this);
        if (phase == Phase::Open) require(step == Step::Audio);
        else if (phase == Phase::Poll) {
            require(step == Step::End && video);
            detail::bump(video->polls);
        } else if (step == Step::Start) {
            require(detail::empty_closes != 0);
            --detail::empty_closes;
        } else require(step == Step::End);
        active = nullptr;
    }
    detail::Video& bind(smk_t* d) {
        auto* v = detail::find(d);
        require(v && (!video || video == v));
        video = v;
        return *v;
    }
};

inline void frame(smk_t* d, bool first, char status) {
    using detail::Step;
    auto* s = active;
    if (!s) return;
    const bool picture = status == 1 || status == 2;
    if (first) {
        require(s->phase == Phase::Open && s->step == Step::Info && picture);
        s->bind(d);
        s->step = Step::First;
    } else {
        require(s->phase == Phase::Poll && (s->step == Step::Start || s->step == Step::Next));
        require(picture || status == 0);
        detail::bump(s->bind(d).next);
        s->step = picture ? Step::Next : Step::Done;
    }
}
inline void sound(UINT32 id) {
    auto* s = active;
    if (!s) return;
    require(s->phase == Phase::Open && s->step == detail::Step::First);
    s->video->id = id;
    s->step = detail::Step::Audio;
}
inline bool finish() {
    require(loading_probe::main_thread());
    require(!active && detail::empty_closes == 0);
    for (unsigned i = 0; i < detail::used; ++i) {
        const auto& v = detail::videos[i];
        require(!v.decoder && v.opens == 1 && v.closes == 1);
        require(v.stops == (v.id == detail::silent ? 0u : 1u));
        require(v.polls >= v.gets && v.polls - v.gets == v.ended && v.next >= v.ended);
    }
    auto* f = std::fopen("smklife.dat", "wx");
    if (!f) return false;
    bool ok = true;
    for (unsigned i = 0; i < detail::used; ++i) {
        const auto& v = detail::videos[i];
        if (std::fprintf(f, "%" PRIu32 " %" PRIu32 " %" PRIu32 " %" PRIu32
                            " %" PRIu32 " %" PRIu32 " %" PRIu32 "\n",
                         v.polls, v.gets, v.next, v.ended, v.stops, v.closes, v.opens) < 0)
            ok = false;
    }
    return std::fclose(f) == 0 && ok;
}
} // namespace smk_lifetime

extern "C" {
smk_t* __wrap_smk_open_memory(const unsigned char* bytes, unsigned long n) {
    using namespace smk_lifetime;
    using detail::Step;
    auto* s = active;
    if (!s) return __real_smk_open_memory(bytes, n);
    require(s->phase == Phase::Open && s->step == Step::Start && bytes && n);
    s->step = Step::Busy;
    auto* d = __real_smk_open_memory(bytes, n);
    require(d && !detail::find(d));
    s->video->decoder = d;
    s->video->opens = 1;
    s->step = Step::Memory;
    return d;
}
char __wrap_smk_info_all(smk_t* d, unsigned long* a, unsigned long* b, double* t) {
    using namespace smk_lifetime;
    using detail::Step;
    auto* s = active;
    if (!s) return __real_smk_info_all(d, a, b, t);
    require(s->phase == Phase::Open && s->step == Step::Memory && !a && !b && t);
    s->bind(d);
    s->step = Step::Busy;
    const char result = __real_smk_info_all(d, a, b, t);
    require(static_cast<signed char>(result) >= 0 && *t > 0.0);
    s->step = Step::Info;
    return result;
}
const unsigned char* __wrap_smk_get_video(smk_t* d) {
    using namespace smk_lifetime;
    using detail::Step;
    auto* s = active;
    if (!s) return __real_smk_get_video(d);
    require(s->phase == Phase::Poll && (s->step == Step::Start || s->step == Step::Next));
    auto& v = s->bind(d);
    s->step = Step::Busy;
    const auto* pixels = __real_smk_get_video(d);
    require(pixels != nullptr);
    detail::bump(v.gets);
    s->pixels = pixels;
    s->step = Step::Pixels;
    return pixels;
}
BOOLEAN __wrap__Z9SoundStopj(UINT32 id) {
#ifdef JA2_TEST_AUDIO_SOURCES
    if (position_probe::stop(id)) return TRUE;
#endif
    using namespace smk_lifetime;
    using detail::Step;
    auto* s = active;
    if (!s) return __real__Z9SoundStopj(id);
    require((s->phase == Phase::Close && s->step == Step::Start) ||
            (s->phase == Phase::Poll && s->step == Step::Done));
    bool match = false;
    for (const auto& v : detail::videos)
        if (v.decoder && (!s->video || s->video == &v) && v.id == id) match = true;
    require(id != detail::silent && match);
    s->step = Step::Busy;
    const BOOLEAN result = __real__Z9SoundStopj(id);
    s->stopped = id;
    s->step = Step::Stop;
    return result;
}
void __wrap_smk_close(smk_t* d) {
    using namespace smk_lifetime;
    using detail::Step;
    auto* s = active;
    if (!s) { __real_smk_close(d); return; }
    require(s->phase != Phase::Open);
    auto& v = s->bind(d);
    const bool in_poll = s->phase == Phase::Poll;
    const auto before = in_poll ? Step::Done : Step::Start;
    require(v.id == detail::silent ? s->step == before
                                   : s->step == Step::Stop && s->stopped == v.id);
    v.stops = s->step == Step::Stop ? 1u : 0u;
    v.ended = in_poll ? 1u : 0u;
    v.decoder = nullptr;
    s->step = Step::Busy;
    __real_smk_close(d);
    v.closes = 1;
    if (in_poll) ++detail::empty_closes;
    s->step = Step::End;
}
}
