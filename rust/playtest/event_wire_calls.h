#pragma once

#include <cstdint>

inline bool clockWireMismatch(const Ja2EventClockFields& fields,
                              const Ja2EventClockBytes& data)
{
    const auto read32 = [&data](unsigned offset) {
        return static_cast<std::uint32_t>(data.bytes[offset]) |
               (static_cast<std::uint32_t>(data.bytes[offset + 1]) << 8) |
               (static_cast<std::uint32_t>(data.bytes[offset + 2]) << 16) |
               (static_cast<std::uint32_t>(data.bytes[offset + 3]) << 24);
    };

    if (static_cast<std::uint32_t>(fields.mode) != read32(0) ||
        fields.resolution != data.bytes[4] ||
        fields.paused != data.bytes[5] ||
        fields.interrupt != data.bytes[6] ||
        fields.super_mode != data.bytes[7] ||
        fields.clock != read32(8) ||
        fields.rate != read32(12) ||
        fields.ambient != data.bytes[16] ||
        fields.env_time != read32(17) ||
        fields.env_day != read32(21) ||
        fields.env_light != data.bytes[25] ||
        fields.query != read32(26) ||
        fields.locked != data.bytes[30] ||
        fields.by_player != data.bytes[31] ||
        fields.clear_flags != data.bytes[32] ||
        fields.compressed != data.bytes[33] ||
        fields.previous != read32(34) ||
        fields.reason != read32(38) ||
        fields.reserved[0] != 0 ||
        fields.reserved[1] != 0)
        return true;

    for (unsigned i = 0; i < 20; ++i)
        if (fields.padding[i] != data.bytes[42 + i])
            return true;

    return false;
}
