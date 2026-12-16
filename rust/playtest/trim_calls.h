#pragma once

#include <cstdint>

namespace trim_calls {
inline bool strip(const Ja2StripInput& input, uint8_t budget, const Ja2StripBlock& result)
{
    if (!budget || budget > 64 || result.written > budget) return false;
    unsigned src = 0, dst = 0;
    while (src < budget && input.units[src]) {
        const auto c = input.units[src++];
        if (!input.units[src]) break;
        switch (c) {
            case 177: break;
            case 178: case 179: case 180: case 181:
                if (input.units[src] == 32) ++src;
                break;
            default:
                if (dst >= result.written || result.units[dst++] != c) return false;
        }
    }
    if (result.consumed != src || result.written != dst) return false;
    while (dst < 64)
        if (result.units[dst++]) return false;
    return true;
}
}
