#include "types.h"
#include "Timer Control.h"
#include "Overhead.h"
#include "Soldier Control.h"
#include "Interface Control.h"
#include "native_game_timer.h"
#include "ja2_clock.h"

#include <algorithm>
#include <array>
#include <cstdlib>
#include <iostream>
#include <string_view>

// The linker sees this symbol only in the private copy of the game object.
bool GameApplyPulse(const ja2::game_timer::Configuration&)
    asm("_ZN12_GLOBAL__N_110ApplyPulseERKN3ja210game_timer13ConfigurationE");

extern INT32 giTimerAirRaidQuote;
extern INT32 giTimerAirRaidDiveStarted;
extern INT32 giTimerAirRaidUpdate;
extern INT32 giTimerCustomizable;

namespace {
struct Calls {
    unsigned accepted{}, clocks{}, countdown{}, errors{};
};

Calls calls;
bool mutateCountdown = false;
bool mutated = false;
unsigned checks = 0;
unsigned callbacks = 0;
UINT32 callbackClock = 0;
const char* stepName = "initial";

template<typename Actual, typename Expected>
void Check(const char* field, Actual actual, Expected expected)
{
    ++checks;
    if (actual == expected) return;
    std::cerr << "FAIL " << stepName << ' ' << field << " expected=" << expected
              << " actual=" << actual << '\n';
    std::exit(1);
}

void OnCustomTimer()
{
    ++callbacks;
    callbackClock = GetJA2Clock();
}

constexpr std::array<INT32, 10> initialSoldier{80, 90, 100, 110, 120, 130, 140, 150, 160, 170};

std::array<INT32*, initialSoldier.size()> SoldierCounters(SOLDIERTYPE& soldier)
{
    auto& t = soldier.timeCounters;
    return {&t.UpdateCounter, &t.DamageCounter, &t.ReloadCounter, &t.FlashSelCounter,
            &t.BlinkSelCounter, &t.PortraitFlashCounter, &t.AICounter, &t.FadeCounter,
            &t.NextTileCounter, &t.PanelAnimateCounter};
}

struct Step {
    const char* name;
    ja2::game_timer::Configuration pulse;
    bool notify;
    UINT32 gameClock, noPauseClock;
    std::array<INT32, 4> standard;
    std::array<INT32, 4> specialized;
    INT32 custom;
    INT32 soldierDelta;
    unsigned callbacksAfterCheck;
    unsigned countdownCalls;
};

// highSpeed, fastForward, explicitFastForward, paused
constexpr ja2::game_timer::Configuration normal{true, false, false, false};
constexpr ja2::game_timer::Configuration paused{true, false, false, true};
constexpr ja2::game_timer::Configuration pausedFast{true, true, true, true};
constexpr ja2::game_timer::Configuration lowSpeed{false, false, false, false};

constexpr unsigned activeCustom = NUMTIMERS + 4 + 1 + initialSoldier.size();
constexpr unsigned inactiveCustom = NUMTIMERS + 4 + initialSoldier.size();
constexpr Step steps[] = {
    {"pause",    paused,     false, 100, 1010, {25, 20, 10, 60}, {40, 50, 60, 70}, 30,  0, 0, 0},
    {"progress", normal,     false, 110, 1020, {15, 10,  0, 50}, {30, 40, 50, 60}, 20, 10, 0, activeCustom},
    {"exact",    normal,     false, 120, 1030, { 5,  0,  0, 40}, {20, 30, 40, 50}, 10, 20, 0, activeCustom},
    {"pause-ff", pausedFast, true,  120, 1040, { 5,  0,  0, 40}, {20, 30, 40, 50}, 10, 20, 0, 0},
    {"expire",   normal,     true,  130, 1050, { 0,  0,  0, 30}, {10, 20, 30, 40},  0, 30, 1, activeCustom},
    {"follow",   normal,     false, 140, 1060, { 0,  0,  0, 20}, { 0, 10, 20, 30},  0, 40, 1, inactiveCustom},
    {"low",      lowSpeed,   true,  150, 1070, { 0,  0,  0, 10}, { 0,  0, 10, 20},  0, 50, 1, inactiveCustom},
};
}

extern "C" Ja2GameTimerDecisionResult __real_ja2_game_timer_accepted_tick(
    uint8_t, uint8_t, uint32_t, uint32_t);
extern "C" Ja2GameTimerClocksResult __real_ja2_game_timer_advance_clocks(
    uint32_t, uint32_t, uint8_t);
extern "C" Ja2GameTimerCountdownResult __real_ja2_game_timer_update_countdown(int32_t, int32_t);

extern "C" Ja2GameTimerDecisionResult __wrap_ja2_game_timer_accepted_tick(
    uint8_t high, uint8_t fast, uint32_t update, uint32_t period)
{
    ++calls.accepted;
    const auto result = __real_ja2_game_timer_accepted_tick(high, fast, update, period);
    calls.errors += result.status != JA2_GAME_TIMER_OK;
    return result;
}

extern "C" Ja2GameTimerClocksResult __wrap_ja2_game_timer_advance_clocks(
    uint32_t game, uint32_t noPause, uint8_t paused)
{
    ++calls.clocks;
    const auto result = __real_ja2_game_timer_advance_clocks(game, noPause, paused);
    calls.errors += result.status != JA2_GAME_TIMER_OK;
    return result;
}

extern "C" Ja2GameTimerCountdownResult __wrap_ja2_game_timer_update_countdown(
    int32_t counter, int32_t timeLeft)
{
    ++calls.countdown;
    auto result = __real_ja2_game_timer_update_countdown(counter, timeLeft);
    calls.errors += result.status != JA2_GAME_TIMER_OK;
    if (mutateCountdown && !mutated && result.status == JA2_GAME_TIMER_OK &&
        counter == 25 && result.counter == 15) {
        std::cerr << "CONTROL " << stepName << " countdown " << result.counter
                  << " -> " << result.counter + 1 << '\n';
        ++result.counter;
        mutated = true;
    }
    return result;
}

int main(int argc, char** argv)
{
    const std::string_view mode = argc > 1 ? argv[1] : "";
    const bool expectRust = mode == "--rust";
    mutateCountdown = expectRust && argc == 3 && std::string_view(argv[2]) == "--mutate-countdown";
    if ((!expectRust && mode != "--cpp") || (argc != 2 && !mutateCountdown)) return 2;

    guiBaseJA2Clock = 100;
    guiBaseJA2NoPauseClock = 1000;
    guiTacticalInterfaceFlags = 0;
    // Keep the live flag clear. The paused pulses carry their own snapshot.
    PauseTime(FALSE);
    std::fill_n(giTimerCounters, NUMTIMERS, 0);
    constexpr std::array<INT32, 4> initialStandard{25, 20, 10, 60};
    std::copy(initialStandard.begin(), initialStandard.end(), giTimerCounters);
    giTimerAirRaidQuote = 40;
    giTimerAirRaidDiveStarted = 50;
    giTimerAirRaidUpdate = 60;
    giTimerTeamTurnUpdate = 70;
    SetCustomizableTimerCallbackAndDelay(30, OnCustomTimer, FALSE);

    auto soldier = SoldierCounters(Menptr[0]);
    for (std::size_t i = 0; i < soldier.size(); ++i) *soldier[i] = initialSoldier[i];
    guiNumMercSlots = 2;
    MercSlots[0] = nullptr;
    MercSlots[1] = &Menptr[0];
    Check("custom installed", gpCustomizableTimerCallback == OnCustomTimer, true);
    Check("custom initial", giTimerCustomizable, 30);
    Check("setup Rust calls", calls.accepted + calls.clocks + calls.countdown, 0u);

    unsigned expectedCallbacksBefore = 0;
    for (const auto& step : steps) {
        stepName = step.name;
        calls = {};
        const auto notify = GameApplyPulse(step.pulse);
        std::cerr << "FFI " << step.name << " accepted=" << calls.accepted
                  << " clocks=" << calls.clocks << " countdown=" << calls.countdown
                  << " errors=" << calls.errors << '\n';
        Check("ffi accepted", calls.accepted, expectRust ? 1u : 0u);
        Check("ffi clocks", calls.clocks, expectRust ? 1u : 0u);
        Check("ffi countdown", calls.countdown, expectRust ? step.countdownCalls : 0u);
        Check("ffi errors", calls.errors, 0u);
        Check("notify", notify, step.notify);
        Check("game clock", GetJA2Clock(), step.gameClock);
        Check("no-pause clock", GetJA2NoPauseClock(), step.noPauseClock);
        Check("TOVERHEAD", giTimerCounters[TOVERHEAD], step.standard[0]);
        for (INT32 i = 1; i < NUMTIMERS; ++i) {
            const auto idx = static_cast<std::size_t>(i);
            Check("standard", giTimerCounters[i], idx < step.standard.size() ? step.standard[idx] : 0);
        }
        const std::array<INT32, 4> special{
            giTimerAirRaidQuote, giTimerAirRaidDiveStarted, giTimerAirRaidUpdate, giTimerTeamTurnUpdate
        };
        for (std::size_t i = 0; i < special.size(); ++i) Check("specialized", special[i], step.specialized[i]);
        for (std::size_t i = 0; i < soldier.size(); ++i) {
            Check("soldier", *soldier[i], initialSoldier[i] - step.soldierDelta);
        }
        Check("custom", giTimerCustomizable, step.custom);
        Check("callback before poll", callbacks, expectedCallbacksBefore);
        Check("custom installed before poll", gpCustomizableTimerCallback != nullptr, expectedCallbacksBefore == 0);
        CheckCustomizableTimer();
        Check("callback after poll", callbacks, step.callbacksAfterCheck);
        Check("custom installed after poll", gpCustomizableTimerCallback != nullptr, step.callbacksAfterCheck == 0);
        Check("callback clock", callbackClock, step.callbacksAfterCheck == 0 ? 0u : 130u);
        expectedCallbacksBefore = step.callbacksAfterCheck;

        std::cout << step.name << " notify=" << notify << " game=" << GetJA2Clock()
                  << " no_pause=" << GetJA2NoPauseClock() << " standard=";
        for (auto v : giTimerCounters) std::cout << ' ' << v;
        std::cout << " specialized=";
        for (auto v : special) std::cout << ' ' << v;
        std::cout << " soldier=";
        for (auto* v : soldier) std::cout << ' ' << *v;
        std::cout << " custom=" << giTimerCustomizable << " installed=" << (gpCustomizableTimerCallback != nullptr)
                  << " callbacks=" << callbacks << " callback_clock=" << callbackClock << '\n';
    }
    if (mutateCountdown) {
        std::cerr << "CONTROL did not trip a check\n";
        return 2;
    }
    std::cout << checks << " checks passed\n";
}
