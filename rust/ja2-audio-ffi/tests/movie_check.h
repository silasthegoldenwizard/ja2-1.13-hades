#pragma once
#include "movie_verify.h"

#include <initializer_list>
#include <iostream>
#include <limits>
#include <stdexcept>
#include <string>
#include <tuple>
#include <variant>

extern "C" {
#include <libavutil/mathematics.h>

Ja2MovieLayout __real_ja2_audio_movie_layout(std::int32_t, std::int32_t);
std::uint32_t __real_ja2_audio_movie_cadence(std::int32_t, std::int32_t);
Ja2MovieTime __real_ja2_audio_movie_time(Ja2MovieClock);
Ja2MovieStep __real_ja2_audio_movie_step(std::uint32_t, std::uint32_t, std::uint32_t,
                                       std::uint32_t, std::int32_t, std::int32_t, std::int32_t);
}

namespace movie_test {
using movie_check::int32_t;
using movie_check::int64_t;
using movie_check::uint32_t;
using movie_check::uint64_t;

inline void require(bool ok, const char* message) {
    if (!ok) throw std::runtime_error(message);
}

using Pair = std::tuple<int32_t, int32_t>;
using StepArgs = std::tuple<uint32_t, uint32_t, uint32_t, uint32_t, int32_t, int32_t, int32_t>;

inline auto clock_args(Ja2MovieClock c) {
    return std::make_tuple(c.first, c.pts, c.duration, c.ms, c.last, c.next,
                           c.default_ms, c.at, c.previous, c.reserved);
}

template<class Args, class Result>
struct Call {
    Args args;
    Result result;
};

using Layout = Call<Pair, Ja2MovieLayout>;
using Cadence = Call<Pair, uint32_t>;
using Time = Call<decltype(clock_args(Ja2MovieClock{})), Ja2MovieTime>;
using Step = Call<StepArgs, Ja2MovieStep>;
using Event = std::variant<Layout, Cadence, Time, Step>;

struct Trace {
    const Event* current;
    const Event* end;
    uint64_t& count;
};
inline Trace* active = nullptr;

template<class Args, class Result>
inline Result checked(const Args& args, Result real, bool valid) {
    require(valid, "Film-ABI: falsches Ergebnis");
    if (!active) return real;
    auto& trace = *active;
    require(trace.current != trace.end, "Film-Dispatch: zusätzlicher Aufruf");
    const auto* event = std::get_if<Call<Args, Result>>(trace.current);
    require(event != nullptr, "Film-Dispatch: falsche Aufrufreihenfolge");
    require(event->args == args, "Film-Dispatch: falsche Argumente");
    ++trace.current;
    ++trace.count;
    return event->result;
}

template<class Run>
inline void replay(uint64_t& count, std::initializer_list<Event> events, Run run) {
    Trace trace{events.begin(), events.end(), count};
    require(active == nullptr, "Film-Dispatch: verschachtelte Prüfung");
    struct Reset { ~Reset() { active = nullptr; } } reset;
    active = &trace;
    run();
    require(trace.current == trace.end, "Film-Dispatch: Aufruf fehlt");
}
} // namespace movie_test

extern "C" {
Ja2MovieLayout __wrap_ja2_audio_movie_layout(std::int32_t w, std::int32_t h) {
    const auto r = __real_ja2_audio_movie_layout(w, h);
    return movie_test::checked(movie_test::Pair{w, h}, r, movie_check::layout(w, h, r));
}

std::uint32_t __wrap_ja2_audio_movie_cadence(std::int32_t n, std::int32_t d) {
    const auto r = __real_ja2_audio_movie_cadence(n, d);
    return movie_test::checked(movie_test::Pair{n, d}, r, movie_check::cadence(n, d, r));
}

Ja2MovieTime __wrap_ja2_audio_movie_time(Ja2MovieClock c) {
    const auto r = __real_ja2_audio_movie_time(c);
    return movie_test::checked(movie_test::clock_args(c), r, movie_check::time(c, r));
}

Ja2MovieStep __wrap_ja2_audio_movie_step(std::uint32_t p, std::uint32_t s, std::uint32_t f,
                                       std::uint32_t w, std::int32_t b,
                                       std::int32_t ps, std::int32_t vs) {
    const auto r = __real_ja2_audio_movie_step(p, s, f, w, b, ps, vs);
    return movie_test::checked(movie_test::StepArgs{p, s, f, w, b, ps, vs}, r,
                               movie_check::step(p, s, f, w, b, ps, vs, r));
}
}

namespace movie_test {
inline uint64_t abi() {
    constexpr auto lo32 = std::numeric_limits<int32_t>::min();
    constexpr auto hi32 = std::numeric_limits<int32_t>::max();
    constexpr auto hi64 = std::numeric_limits<int64_t>::max();
    constexpr auto max32 = std::numeric_limits<uint32_t>::max();
    constexpr auto max64 = std::numeric_limits<uint64_t>::max();
    uint64_t count = 0;
    const auto verify = [&count](bool ok, const char* message) {
        require(ok, message);
        ++count;
    };

    const int32_t axes[] = {lo32, -1, 0, 1, 2, 31, 32, 33, 2159, 2160, 2161, 3072, 4095, 4096, 4097, hi32};
    for (auto w : axes)
        for (auto h : axes)
            verify(movie_check::layout(w, h, __real_ja2_audio_movie_layout(w, h)),
                   "Film-ABI: Layout");

    const int32_t rates[] = {lo32, -1000, -1, 0, 1, 2, 3, 10, 11, 16, 24, 25, 30, 80, 240,
                             1000, 1001, 2000, 2001, 30000, 214748364, 214748365, 2147483640, hi32};
    for (auto n : rates) {
        for (auto d : rates) {
            const auto r = __real_ja2_audio_movie_cadence(n, d);
            bool agrees = true;
            if (n > 0 && d > 0 && av_q2d({n,d}) >= 0.1 && av_q2d({n,d}) <= 1000) {
                const AVRational rate{n, d};
                const auto ms = av_rescale_q(1, av_inv_q(rate), {1, 1000});
                agrees = r == (ms > 0 && ms <= max32 ? static_cast<uint32_t>(ms) : 0u);
            }
            verify(agrees && movie_check::cadence(n, d, r), "Film-ABI: Kadenz");
        }
    }

    const auto check_time = [&](Ja2MovieClock c) {
        const auto r = __real_ja2_audio_movie_time(c);
        verify(movie_check::time(c, r), "Film-ABI: Uhr");
        return r;
    };
    const int64_t stamps[] = {NoPts, NoPts + 1, -1, 0, 1, 999, hi64 - 1, hi64};
    const uint64_t times[] = {0, 1, max32 - 10000u, max32 - 1u, max32,
                              uint64_t{max32} + 1, max64};
    for (auto first : stamps) {
        for (auto pts : stamps) {
            for (int64_t duration : {NoPts, int64_t{-1}, int64_t{0}, int64_t{1}, hi64}) {
                for (auto next : times) {
                    for (AVRational base : {AVRational{1, 1000}, {1, 2000}, {1001, 30000}}) {
                        Ja2MovieClock c{first, pts, duration, 0, 1, next, 40, 0, 0, 0};
                        auto r = check_time(c);
                        for (unsigned i = 0; i < 2 && (r.action == 1 || r.action == 2); ++i) {
                            c.previous = r.action;
                            c.first = r.first;
                            c.at = r.at;
                            c.ms = av_rescale_q(r.scale, base, {1, 1000});
                            r = check_time(c);
                        }
                    }
                }
            }
        }
    }
    for (uint32_t previous : {0u, 1u, 2u, 3u, max32})
        for (uint32_t reserved : {0u, 1u, max32})
            for (auto ms : {NoPts, int64_t{-1}, int64_t{0}, int64_t{1}, int64_t{10000},
                            int64_t{10001}, static_cast<int64_t>(max32), hi64})
                for (auto at : times)
                    for (auto last : times)
                        for (uint64_t fallback : {uint64_t{0}, uint64_t{10000},
                                                  uint64_t{10001}, max64})
                            check_time({-5, 4, 1, ms, last, at, fallback, at, previous, reserved});

    const int32_t sizes[] = {lo32, -1, 0, 1, MaxPacketBytes, MaxPacketBytes + 1, hi32};
    for (uint32_t p = 0; p <= 19; ++p)
        for (uint32_t s : {0u, 1u, 2u, 3u, 4u, max32})
            for (uint32_t f = 0; f <= 33; ++f)
                for (uint32_t w : {0u, 1u, 65535u, 65536u, 65537u, max32})
                    for (auto b : sizes)
                        for (int32_t ps : {lo32, -1, 0, 1, hi32})
                            for (int32_t vs : {-1, 1})
                                verify(movie_check::step(p, s, f, w, b, ps, vs,
                                           __real_ja2_audio_movie_step(p, s, f, w, b, ps, vs)),
                                       "Film-ABI: Dekodierschritt");
    verify(movie_check::step(max32, 0, max32, max32, 0, 0, 0,
                             __real_ja2_audio_movie_step(max32, 0, max32, max32, 0, 0, 0)),
           "Film-ABI: ungültiger Dekodierschritt");
    return count;
}

inline uint64_t dispatch() {
    uint64_t count = 0;
    {
        Fixture f;
        f.d.width = 7;
        f.d.height = 3;
        f.format.rate = {30000, 1001};
        replay(count, {Layout{{7, 3}, {128, 512}}, Cadence{{30000, 1001}, 73}}, [&] {
            require(f.d.plan(), "Film-Dispatch: Planung fehlgeschlagen");
            require(f.format.guesses == 1 && f.d.defaultDuration == 73,
                    "Film-Dispatch: Kadenz nicht übernommen");
            require(f.d.pitch == 128 && f.d.rgb.size() == 512u + AV_INPUT_BUFFER_PADDING_SIZE,
                    "Film-Dispatch: Layout nicht übernommen");
        });
    }
    {
        Fixture f;
        f.s1.time_base = {1, 2000};
        f.frame.best_effort_timestamp = 315;
        f.frame.duration = 6;
        f.d.lastTime = 8;
        f.d.nextTime = 23;
        f.d.defaultDuration = 73;
        NativeVideoDecoder::Frame out{};
        replay(count, {
            Time{clock_args({NoPts, 315, 6, 0, 8, 23, 73, 0, 0, 0}), {301, 34, 0, 0, 1, 0}},
            Time{clock_args({301, 315, 6, 17, 8, 23, 73, 0, 1, 0}), {302, 38, 29, 0, 2, 0}},
            Time{clock_args({302, 315, 6, 19, 8, 23, 73, 29, 2, 0}), {303, 0, 41, 53, 6, 0}}
        }, [&] {
            require(f.d.convert(out), "Film-Dispatch: Zeitumrechnung fehlgeschlagen");
            require(out.at == 41 && out.duration == 53 && f.d.firstPts == 303 &&
                    f.d.lastTime == 41 && f.d.nextTime == 94,
                    "Film-Dispatch: Uhrergebnis nicht übernommen");
        });
    }
    {
        Fixture f;
        NativeVideoDecoder::Frame out{};
        replay(count, {
            Time{clock_args({NoPts, NoPts, 0, 0, 0, 0, 40, 0, 0, 0}), {71, 0, 0, 0, 5, 0}}
        }, [&] {
            require(!f.d.convert(out) && !f.d.error.empty() && f.d.firstPts == 71,
                    "Film-Dispatch: Uhrfehler nicht übernommen");
        });
    }
    {
        Fixture f;
        f.script.receive.steps = {IoError};
        f.script.read.steps = {{0, 123, AV_PKT_FLAG_CORRUPT, 3}};
        NativeVideoDecoder::Frame out{};
        replay(count, {
            Step{{0, 0, 0, 0, 0, 0, 1}, {1, 17}},
            Step{{1, 3, 0, 17, 0, 0, 1}, {10, 23}},
            Step{{10, 0, 16, 23, 123, 3, 1}, {14, 31}},
            Step{{14, 0, 0, 31, 0, 0, 1}, {3, 37}}
        }, [&] {
            const auto r = f.d.next(out);
            require(!r.frame && r.eof && !r.error && f.d.finished && !f.d.inputEof &&
                    !f.script.packetLive && !f.script.frameLive &&
                    f.script.counts() == Counts{1, 1, 0, 0, 1, 0},
                    "Film-Dispatch: Dekodierschritt nicht ausgeführt");
        });
    }
    return count;
}
} // namespace movie_test

inline int run_movie_check(const std::string& mode) {
    movie_test::require(mode == "--abi" || mode == "--dispatch", "Unbekannter Filmprüfmodus");
    const bool abi = mode == "--abi";
    const auto count = abi ? movie_test::abi() : movie_test::dispatch();
    std::cout << "PASS: " << count << " movie decisions " << (abi ? "abi" : "dispatch")
              << " checks\n";
    return 0;
}
