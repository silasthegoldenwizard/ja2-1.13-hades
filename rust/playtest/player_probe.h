#pragma once

#include <array>
#include <cstdint>
#include <cinttypes>
#include <cstdio>
#include <limits>

#include "smk_probe.h"
#include "bink_picture.h"

struct SMKFLIC;
struct BINKFLIC;

extern "C" {
void __real__Z13SmkInitializev();
void __real__Z14BinkInitializePvjj(void*, UINT32, UINT32);
SMKFLIC* __real__Z11SmkPlayFlicPKcjjh(const CHAR8*, UINT32, UINT32, BOOLEAN);
BINKFLIC* __real__Z12BinkPlayFlicPKcjjj(const CHAR8*, UINT32, UINT32, UINT32);
BOOLEAN __real__Z12SmkPollFlicsv();
BOOLEAN __real__Z13BinkPollFlicsv();
void __real__Z12SmkCloseFlicP7SMKFLIC(SMKFLIC*);
void __real__Z13BinkCloseFlicP8BINKFLIC(BINKFLIC*);
void __real__Z11SmkShutdownv();
void __real__Z17BinkShutdownVideov();
}

namespace player_probe {
namespace detail {
struct Row {
    UINT32 op, format, result, x, y, flag, count;
};

inline struct State {
    std::array<Row, 128> rows{};
    std::size_t used = 0;
    UINT32 ready = 0, stopped = 0, active = 0;
    const void* handle = nullptr;
    bool bad = false;

    void add(UINT32 op, UINT32 f, UINT32 result = 0,
             UINT32 x = 0, UINT32 y = 0, UINT32 flag = 0) noexcept {
        if (op == 3 && used != 0) {
            auto& prev = rows[used - 1];
            if (prev.op == 3 && prev.format == f && prev.result == result) {
                if (prev.count == (std::numeric_limits<UINT32>::max)()) bad = true;
                else ++prev.count;
                return;
            }
        }
        if (used == rows.size()) { bad = true; return; }
        rows[used++] = Row{op, f, result, x, y, flag, 1};
    }
} state;

inline thread_local bool scoped = false;
inline thread_local bool backend = false;

// Verschachtelte Dienstaufrufe werden nur durchgereicht.
struct Call {
    const bool observe = scoped && !backend;
    Call() noexcept { if (observe) backend = true; }
    ~Call() { if (observe) backend = false; }
    Call(const Call&) = delete;
    Call& operator=(const Call&) = delete;
};

inline void initialized(UINT32 f, UINT32 x = 0, UINT32 y = 0) noexcept {
    if ((state.ready & f) != 0 || state.stopped != 0) state.bad = true;
    state.ready |= f;
    state.add(1, f, 0, x, y);
}

template<class P, class F>
P* start(P* (*real)(const CHAR8*, UINT32, UINT32, F), UINT32 f,
         const CHAR8* name, UINT32 x, UINT32 y, F flag) {
    Call call;
    if (call.observe && (!name || *name == '\0' || state.ready != 3))
        state.bad = true;
    const smk_lifetime::Scope opening(call.observe && f == 1, smk_lifetime::Phase::Open);
    const smk_probe::Scope smk(call.observe && f == 1);
    P* const p = real(name, x, y, flag);
    if (call.observe) {
        if (p) {
            if (f == 2) bink_picture::opened(reinterpret_cast<const BINKFLIC*>(p));
            if (state.handle) state.bad = true;
            else { state.handle = p; state.active = f; }
        }
        state.add(2, f, p ? 1u : 0u, x, y, static_cast<UINT32>(flag));
    }
    return p;
}

inline BOOLEAN poll(BOOLEAN (*real)(), UINT32 f) {
    Call call;
    const smk_lifetime::Scope polling(call.observe && f == 1, smk_lifetime::Phase::Poll);
    bink_picture::Poll movie(call.observe && f == 2);
    const BOOLEAN result = real();
    movie.result(result);
    if (call.observe) {
        if ((state.ready & f) == 0 || state.active != f || !state.handle) state.bad = true;
        state.add(3, f, result);
    }
    return result;
}

template<class P>
void close(void (*real)(P*), UINT32 f, P* p) {
    Call call;
    if (call.observe) {
        // Vor dem Schließen ist der Bink-Platz auch nach dem automatischen Ende noch gültig.
        const bool match = p && state.active == f && state.handle == p;
        if (match) {
            if (f == 2) bink_picture::closed(reinterpret_cast<const BINKFLIC*>(p));
            state.handle = nullptr;
            state.active = 0;
        }
        else state.bad = true;
        state.add(4, f, match ? 1u : 0u);
    }
    const smk_lifetime::Scope closing(call.observe && f == 1, smk_lifetime::Phase::Close);
    real(p);
}

inline void shutdown(void (*real)(), UINT32 f) {
    Call call;
    real();
    if (call.observe) {
        if ((state.stopped & f) != 0 || state.active == f) state.bad = true;
        state.ready &= ~f;
        state.stopped |= f;
        state.add(5, f);
        if (state.stopped == 3) state.stopped = 0;
    }
}
} // namespace detail

class Scope {
    const bool owner_ = !detail::scoped && !detail::backend;
public:
    Scope() noexcept {
        if (owner_) detail::scoped = true;
        else detail::state.bad = true;
    }
    ~Scope() { if (owner_) detail::scoped = false; }
    Scope(const Scope&) = delete;
    Scope& operator=(const Scope&) = delete;
};

inline bool finish() noexcept {
    const auto& s = detail::state;
    if (s.bad || s.handle || s.active || s.ready || s.stopped || s.used == 0) return false;
    std::FILE* const out = std::fopen("player.dat", "wx");
    if (!out) return false;
    bool ok = true;
    for (std::size_t i = 0; i < s.used; ++i) {
        const auto& r = s.rows[i];
        if (std::fprintf(out, "%" PRIu32 " %" PRIu32 " %" PRIu32 " %" PRIu32
                              " %" PRIu32 " %" PRIu32 " %" PRIu32 "\n",
                         std::uint32_t(r.op), std::uint32_t(r.format),
                         std::uint32_t(r.result), std::uint32_t(r.x),
                         std::uint32_t(r.y), std::uint32_t(r.flag),
                         std::uint32_t(r.count)) < 0) {
            ok = false;
            break;
        }
    }
    if (std::ferror(out)) ok = false;
    if (std::fclose(out) != 0) ok = false;
    return ok;
}
} // namespace player_probe

// Diese Definitionen gehören in genau eine Übersetzungseinheit.
extern "C" {
void __wrap__Z13SmkInitializev() {
    player_probe::detail::Call call;
    __real__Z13SmkInitializev();
    if (call.observe) player_probe::detail::initialized(1);
}
void __wrap__Z14BinkInitializePvjj(void* window, UINT32 w, UINT32 h) {
    player_probe::detail::Call call;
    if (call.observe && window != nullptr) player_probe::detail::state.bad = true;
    __real__Z14BinkInitializePvjj(window, w, h);
    if (call.observe) player_probe::detail::initialized(2, w, h);
}
SMKFLIC* __wrap__Z11SmkPlayFlicPKcjjh(const CHAR8* n, UINT32 x, UINT32 y, BOOLEAN a) {
    return player_probe::detail::start(__real__Z11SmkPlayFlicPKcjjh, 1, n, x, y, a);
}
BINKFLIC* __wrap__Z12BinkPlayFlicPKcjjj(const CHAR8* n, UINT32 x, UINT32 y, UINT32 f) {
    return player_probe::detail::start(__real__Z12BinkPlayFlicPKcjjj, 2, n, x, y, f);
}
BOOLEAN __wrap__Z12SmkPollFlicsv() {
    return player_probe::detail::poll(__real__Z12SmkPollFlicsv, 1);
}
BOOLEAN __wrap__Z13BinkPollFlicsv() {
    return player_probe::detail::poll(__real__Z13BinkPollFlicsv, 2);
}
void __wrap__Z12SmkCloseFlicP7SMKFLIC(SMKFLIC* p) {
    player_probe::detail::close(__real__Z12SmkCloseFlicP7SMKFLIC, 1, p);
}
void __wrap__Z13BinkCloseFlicP8BINKFLIC(BINKFLIC* p) {
    player_probe::detail::close(__real__Z13BinkCloseFlicP8BINKFLIC, 2, p);
}
void __wrap__Z11SmkShutdownv() {
    player_probe::detail::shutdown(__real__Z11SmkShutdownv, 1);
}
void __wrap__Z17BinkShutdownVideov() {
    player_probe::detail::shutdown(__real__Z17BinkShutdownVideov, 2);
}
}
