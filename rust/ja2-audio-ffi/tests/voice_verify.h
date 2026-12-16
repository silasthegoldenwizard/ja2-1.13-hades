#pragma once
#include "ja2_audio.h"
#include <cstddef>
#include <cstdint>
#include <cstring>

namespace voice_check {
using U = std::uint32_t;
inline bool control(U op, U flags, U volume, U pan, U value, Ja2AudioControl result) {
    const bool live = flags == 1;
    U expected = 0;
    switch (op) {
        case 0:
        case 1:
            expected = live;
            break;
        case 2:
            expected = live;
            if (live) volume = value > 127 ? 254 : value * 2;
            break;
        case 3:
            expected = live;
            if (live) pan = value > 255 ? 255 : value;
            break;
        case 4:
            expected = live ? volume / 2 : UINT32_MAX;
            break;
        case 5:
            expected = value > 127 ? 127 : value;
            break;
    }
    return result.volume == volume && result.pan == pan && result.result == expected;
}

inline bool selected(U op, const Ja2AudioFlags& flags, Ja2AudioSelection result) {
    U count = 0;
    for (unsigned i = 0; i < 128; ++i) {
        const unsigned f = flags.slots[i];
        const bool chosen = (f & 1u) && (op == 0 || (op == 1 && (f & 2u)) ||
            (op == 2 && (f & 4u)) || (op == 3 && !(f & 2u)));
        const auto half = i < 64 ? result.low : result.high;
        if (((half >> (i & 63u)) & 1u) != chosen) return false;
        count += chosen;
    }
    return result.count == count && result.reserved == 0;
}

struct History {
    Ja2AudioHistory expected;
    U result = UINT32_MAX;
    History(const Ja2AudioHistory& before, U op, U id, U outcome) : expected(before) {
        if (op == 0 && !outcome) {
            result = 0;
            if (id != UINT32_MAX) {
                for (unsigned i = 0; i < 256; ++i) {
                    if (expected.ids[i] == id) { result = expected.results[i]; break; }
                }
            }
        } else if (op == 1 && id != UINT32_MAX && !outcome) {
            result = 0;
            for (unsigned i = 0; i < 256; ++i) {
                if (expected.ids[i] != id) continue;
                expected.ids[i] = UINT32_MAX;
                expected.results[i] = 0;
                ++result;
            }
        } else if (op == 2 && id != UINT32_MAX && outcome >= 2 && outcome <= 4) {
            result = expected.next++ % 256;
            expected.ids[result] = id;
            expected.results[result] = outcome;
        }
    }
    bool matches(const Ja2AudioHistory& state, U observed) const {
        static_assert(sizeof(Ja2AudioHistory) == 2052);
        return result == observed && !std::memcmp(&state, &expected, sizeof expected);
    }
};
}
