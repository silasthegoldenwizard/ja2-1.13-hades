#pragma once
#include "ja2_audio.h"
#include <cstddef>
#include <cstdint>

namespace cache_check {
inline bool key(Ja2AudioKey input, Ja2AudioKey result) {
    bool equal = true;
    for (std::size_t i = 0; i < 64; ++i) {
        const unsigned b = input.bytes[i];
        const unsigned expected = b == 0x5c ? 0x2f :
            (b >= 0x41 && b <= 0x5a ? b + 0x20 : b);
        equal &= result.bytes[i] == expected;
    }
    return equal;
}

inline bool change(std::uint32_t operation, std::uint32_t flags,
                   std::uint32_t hits, std::uint32_t value,
                   Ja2AudioCacheChange result) {
    switch (operation) {
    case 0: flags = 1; break;
    case 1:
        ++hits;
        if (value == 0) flags |= 2;
        break;
    case 2: flags |= 2; break;
    case 3: flags &= ~std::uint32_t{2}; break;
    case 4: flags |= value; break;
    case 5: flags &= ~value; break;
    case 6: flags |= 6; break;
    case 7:
        if (flags & 4) flags &= ~std::uint32_t{6};
        break;
    }
    return (result.flags == flags) & (result.hits == hits);
}

inline bool admit(std::uint32_t phase, std::uint32_t limit,
                  std::size_t requested, std::size_t used,
                  std::uint32_t result) {
    constexpr std::size_t hard = 64 * 1024 * 1024;
    switch (phase) {
    case 0: return result == (requested <= limit ? 2u : 1u);
    case 2: return result == (used + requested <= limit ? 4u : 3u);
    case 4: return result == (used + requested <= hard ? 5u : 3u);
    case 5: return result == (used == 0xffffffffu ? 3u : 6u);
    default: return result == 0;
    }
}

inline bool rule(std::uint32_t operation, std::size_t value,
                 std::size_t used, std::uint32_t result) {
    constexpr std::size_t hard = 64 * 1024 * 1024;
    const auto low = static_cast<std::uint32_t>(value);
    switch (operation) {
    case 0: return result == (used <= low && low <= hard ? 1u : 0u);
    case 1: return result == (low == 0 ? 256u * 8024u : low);
    case 2: return result == (used < low ? 1u : 0u);
    case 3: return result == (low != 0xffffffffu && used == 0 ? 1u : 0u);
    case 4: return result == (used + value <= hard ? 1u : 0u);
    default: return result == 0;
    }
}
}
