#pragma once

#include <algorithm>
#include <cstdint>

namespace post_calls {
inline bool scan(const Ja2PostIds& chunk, int32_t wanted, int32_t highest, const Ja2PostScan& out)
{
    if (chunk.count > 32) return false;
    const auto* begin = chunk.ids;
    const auto* end = begin + chunk.count;
    const auto* first = wanted == -1 ? end : std::find(begin, end, wanted);
    highest = std::max(highest, 0);
    if (chunk.count) highest = std::max(highest, *std::max_element(begin, end));
    return out.found == (first == end ? -1 : first - begin) && out.highest == highest;
}

inline bool header(const Ja2PostInput& input, const Ja2PostHeader& out)
{
    const int64_t id = input.nonempty ? int64_t(std::max(input.highest, 0)) + 1 : 0;
    if (id >= 4000 || out.id != id || out.date != uint32_t(input.date) ||
        out.offset != uint16_t(input.offset) || out.length != uint16_t(input.length) ||
        out.read != input.read || out.fresh != 1) return false;
    bool ended = false;
    for (unsigned i = 0; i < 128; ++i) {
        if (!input.subject[i]) ended = true;
        if (out.subject[i] != (ended ? 0 : input.subject[i])) return false;
    }
    return ended;
}

inline bool remove(int32_t id, uint8_t nonempty, uint8_t found, uint8_t prev, uint8_t next, uint8_t action)
{
    if (!nonempty || id < 0 || id >= 4000) return action == 0;
    if (!found) return action == 1;
    return action == (prev ? (next ? 23 : 7) : (next ? 27 : 11));
}
}
