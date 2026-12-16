#pragma once

#include <cstdint>

namespace light_check {

inline bool power(std::uint32_t flags, std::uint8_t group, std::uint8_t on,
                  std::uint8_t result) noexcept {
    if (group > 1 || on > 1) return false;
    const unsigned type = group == 0 ? 0x100u : 0x80u;
    const bool eligible = (flags & 1) && (flags & type) && !(flags & 0x40);
    return result == (eligible && (on ? !(flags & 2) : (flags & 2) != 0));
}

inline bool ambient(std::uint8_t environment, std::int8_t temperature, std::uint8_t result) noexcept {
    return result == (temperature == 2 ? 2 : environment);
}

inline bool weather(std::uint8_t ambient, std::uint8_t environment, std::uint32_t kind,
                    std::uint8_t result) noexcept {
    if (kind == 0 || kind > 4) return result == ambient;
    constexpr unsigned delta[] = {0, 1, 2, 5, 1};
    const unsigned adjusted = environment + delta[kind];
    return result == (adjusted > 12 ? 12 : adjusted);
}

} // namespace light_check
