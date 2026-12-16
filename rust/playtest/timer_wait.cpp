#include "native_game_timer.h"
#ifdef P710_RUST_GAME_TIMER
#include "ja2_clock.h"
#endif

#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <initializer_list>

namespace {
using Time = std::uint64_t;
constexpr Time last = UINT64_MAX;
constexpr Time half = Time{1} << 63;
unsigned checked = 0;
Time digest = UINT64_C(1469598103934665603);
#ifdef P710_RUST_GAME_TIMER
unsigned calls = 0;
bool mutate = false;
#endif

void check(Time now, Time value)
{
    // Bei genau diesem Abstand würde C++ den kleinsten int64_t negieren.
    if (now > value && now - value == half) return;
    auto deadline = value;
    const auto wait = ja2::game_timer::NextWait(now, deadline);
    const bool early = value - now <= 15000;
    const bool late = now - value <= 15000;
    const auto expected = early ? value - now : late ? 0 : 125;
    const auto next = early || late ? value : now + 125;
    if (wait != expected || deadline != next) {
        std::fprintf(stderr, "FAIL wait=%u deadline=%llu expected=%llu next=%llu\n", wait,
                     static_cast<unsigned long long>(deadline), static_cast<unsigned long long>(expected),
                     static_cast<unsigned long long>(next));
        std::exit(1);
    }
    ++checked;
    for (Time v : {now, value, Time{wait}, deadline}) {
        for (int shift = 0; shift < 64; shift += 8)
            digest = (digest ^ ((v >> shift) & 0xffu)) * UINT64_C(1099511628211);
    }
}
}

#ifdef P710_RUST_GAME_TIMER
extern "C" Ja2GameTimerWaitResult __real_ja2_game_timer_next_wait(Time, Time);
extern "C" Ja2GameTimerWaitResult __wrap_ja2_game_timer_next_wait(Time now, Time deadline)
{
    auto result = __real_ja2_game_timer_next_wait(now, deadline);
    if (result.status != JA2_GAME_TIMER_OK) std::exit(2);
    ++calls;
    if (mutate && now == last - 5 && deadline == 4) {
        result.wait_microseconds = 125;
        result.deadline = 119;
        std::fputs("CONTROL previous unsigned distance\n", stderr);
    }
    return result;
}
#endif

int main(int argc, char** argv)
{
#ifdef P710_RUST_GAME_TIMER
    if (argc != 1 && (argc != 2 || std::strcmp(argv[1], "--mutate-wrap") != 0)) return 2;
#else
    (void)argv;
    if (argc != 1) return 2;
#endif
    for (Time delta = 0; delta <= 15001; ++delta) {
        for (Time now : {Time{0}, Time{1}, Time{124}, Time{15000}, half - 1, half,
                         half + 1, last - 15000, last - 5, last}) {
            check(now, now + delta);
            check(now, now - delta);
        }
    }
    for (Time now : {Time{0}, Time{1}, Time{2}, half - 1, half, half + 1, last - 1, last})
        for (Time distance : {half - 1, half, half + 1}) check(now, now + distance);
    Time state = UINT64_C(0x87a65ef32891b583);
    auto sample = [&]() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        return state;
    };
    for (unsigned i = 0; i < 1000000; ++i) {
        const auto now = sample();
        check(now, sample());
    }
    ja2::game_timer::Configuration cfg{};
    cfg.highSpeed = true;
    cfg.fastForward = false;
    cfg.updateMicroseconds = 10;
    cfg.fastForwardMicroseconds = 10;
    Time now = last - 5, deadline = now - 1;
    if (!ja2::game_timer::DecideTick(cfg, now, deadline).tick || deadline != 4) return 2;
#ifdef P710_RUST_GAME_TIMER
    mutate = argc == 2;
#endif
    check(now, deadline);
#ifdef P710_RUST_GAME_TIMER
    if (calls != checked) return 2;
#endif
    std::printf("PASS: %u waits digest=0x%016llx\n", checked, static_cast<unsigned long long>(digest));
    return 0;
}
