#pragma once
#include <cstdint>

namespace route_calls {
inline bool matches(std::uint8_t channel, std::uint8_t priority,
                    std::uint8_t disabled, std::uint8_t compressed,
                    std::int16_t filter, std::uint8_t build,
                    std::uint16_t color, std::uint16_t debug_color,
                    std::uint16_t dialogue_color, std::uint16_t beta_color,
                    std::uint16_t test_color, Ja2MessagePlan observed)
{
    constexpr std::uint8_t Screen = 0, Tactical = 1, Map = 2;
    constexpr std::uint8_t DebugBit = 1, BetaBit = 2, TestBit = 4;
    constexpr std::uint8_t Interface = 0, Dialog = 1, Debug = 3;
    constexpr std::uint8_t Ui = 4, Error = 5, Beta = 6, Test = 7;
    constexpr std::uint8_t MapMiddle = 8, MapUpper = 9, MapLower = 10, Skull = 11;

    if (channel > Map || compressed > 1 || (build & ~(DebugBit | BetaBit | TestBit)))
        return false;

    const bool debug_build = (build & DebugBit) != 0;
    const bool beta_enabled = (build & (BetaBit | TestBit)) != 0;
    const bool test_build = (build & TestBit) != 0;
    const bool version = priority == Beta || priority == Test;
    const bool enabled = priority == Beta ? beta_enabled : test_build;

    // Frühe Sperren vor jeder Formatierung
    std::uint8_t before = 1;
    if (channel == Tactical) {
        if (compressed == 1 ||
            (disabled == 1 && priority != Error && priority != Interface) ||
            (filter != -1 && filter != priority))
            before = 0;
    } else if (disabled == 1 && (version || priority == Debug)) {
        before = 0;
    }

    // Sonderpfade vor der regulären Formatierung
    if (before == 1) {
        if (version) {
            if (!enabled)
                before = channel == Map && priority == Test ? 2 : 0;
            else if (channel != Screen)
                before = 3;
        } else if (channel == Screen && priority == Debug && !debug_build) {
            before = 0;
        } else if (channel == Map) {
            if (priority == Ui) before = 4;
            else if (priority == Skull) before = 5;
            else if (priority == Error) before = 6;
            else if (priority == MapMiddle || priority == MapUpper ||
                     priority == MapLower) before = 7;
        }
    }
    if (observed.before != before)
        return false;

    // Debug erst nach regulärer Formatierung prüfen
    const bool regular = before == 1 || before == 3;
    std::uint8_t after = 0;
    if (regular && channel != Screen && priority == Debug)
        after = !debug_build ? 1 : (channel == Map ? 2 : 0);
    if (observed.after != after)
        return false;

    // Abgewiesene Pfade behalten die Eingabefarbe
    if (regular && after != 1) {
        if (priority == Beta) color = beta_color;
        else if (priority == Test) color = test_color;
        else if (priority == Debug) color = debug_color;
        else if (priority == Dialog && channel != Screen) color = dialogue_color;
    }
    return observed.color == color;
}
}
