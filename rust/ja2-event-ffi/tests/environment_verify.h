#pragma once

#include <cstdint>

namespace environment_check {

inline bool daylight(std::uint8_t nightOn, std::uint8_t nightOff,
                     std::uint8_t primeOn, std::uint8_t primeOff,
                     const Ja2DaylightPlan& plan) noexcept {
    static_assert(sizeof(plan.entries) == 30 * sizeof(Ja2DaylightEntry));
    const auto matches = [&](unsigned index, unsigned minute, unsigned kind, unsigned param) {
        const auto& row = plan.entries[index];
        return row.minute == minute && row.kind == kind && row.param == param;
    };
    for (unsigned i = 0; i < 9; ++i) {
        if (!matches(i, 407 + 2 * i, 0, 11 - i) || !matches(17 + i, 1257 + 2 * i, 0, 4 + i))
            return false;
    }
    constexpr unsigned minutes[] = {480, 540, 1020, 1140, 540, 720, 840, 1020};
    constexpr unsigned codes[] = {1, 2, 1, 0, 4, 5, 4, 3};
    for (unsigned i = 0; i < 8; ++i)
        if (!matches(9 + i, minutes[i], 1, codes[i])) return false;
    const unsigned hours[] = {nightOn, nightOff, primeOn, primeOff};
    for (unsigned i = 0; i < 4; ++i)
        if (!matches(26 + i, hours[i] == 24 ? 0 : hours[i] * 60, i + 2, 0)) return false;
    return true;
}

inline bool temperature(std::uint8_t code, Ja2TemperatureWrite change) noexcept {
    if (code > 5) return change.target == 0 && change.value == 0;
    return change.target == 1 + code / 3 && change.value == code % 3;
}

inline bool sector(std::int8_t depth, std::uint8_t desert, std::uint32_t weather,
                   std::uint8_t local, std::uint8_t global, std::int8_t value) noexcept {
    if (depth > 0) return value == 0;
    const bool wet = weather == 1 || weather == 2;
    return static_cast<std::uint8_t>(value) == (desert && !wet ? local : global);
}

} // namespace environment_check
