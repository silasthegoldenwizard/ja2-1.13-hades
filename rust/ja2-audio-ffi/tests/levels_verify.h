#pragma once
#include "ja2_audio.h"
#include <algorithm>
#include <cmath>
#include <cstdint>

namespace level_check {
inline bool gain(std::uint32_t operation, std::uint32_t input, std::uint32_t level, Ja2AudioGain actual) {
    if (operation < 2) return actual.ok == 1 && actual.value == (input < 127 ? input : 127);
    if (operation < 4) {
        const float fraction = static_cast<float>(input) / 127.f;
        const double biased = static_cast<double>(fraction * static_cast<float>(level)) + .5;
        if (biased < 4294967296.)
            return actual.ok == 1 && actual.value == static_cast<std::uint32_t>(biased);
    }
    return actual.ok == 0 && !actual.value;
}

inline bool space(std::uint32_t operation, Ja2AudioProjection p, std::int8_t initial, std::int32_t actual) {
    const int width = p.right - p.left;
    const int height = p.bottom - p.top;
    const auto dx = static_cast<std::int16_t>(p.left + width / 2 - p.x);
    const auto dy = static_cast<std::int16_t>(p.top + height / 2 - p.y);
    const int ax = static_cast<std::int16_t>(std::abs(static_cast<int>(dx)));
    const int ay = static_cast<std::int16_t>(std::abs(static_cast<int>(dy)));
    if (operation < 2) {
        if (ax <= 64) return actual == 128;
        if (ax > width / 2) return actual == (dx > 0 ? 0 : 255);
        return actual == (dx > 0 ? 96 : 160);
    }
    if (operation == 2) {
        if ((ax <= 64 && ay <= 64) || (ax <= width / 2 && ay <= height / 2))
            return actual == initial;
        return actual == (initial > 50 ? initial - 25 : 25);
    }
    if (operation != 3 || std::abs(width) > 21845 || std::abs(height) > 21845)
        return actual == INT32_MIN;
    const auto x = static_cast<std::int16_t>(width * 1.5);
    const auto y = static_cast<std::int16_t>(height * 1.5);
    const auto radius = std::sqrt(static_cast<double>(x*x) + y*y);
    const auto distance = std::sqrt(static_cast<double>(ax*ax) + ay*ay);
    if (!distance) return actual == initial;
    if (!radius) return actual == INT32_MIN;
    const double n = distance > radius ? radius : distance;
    return actual == static_cast<std::int8_t>(initial * ((radius - n) / radius));
}
}
